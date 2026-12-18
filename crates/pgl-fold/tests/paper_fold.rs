#[path = "../examples/support/mod.rs"]
mod support;
use pgl_core::{paper_params::*, *};
use pgl_fold::*;

#[test]
fn r1cs_full_ring_moduli_and_ranks_for_each_arity() {
    for profile in &PAPER_PROFILES[..3] {
        // n=8 => t=3 exercises delta,delta^2,delta^4. m=9 also verifies that
        // standalone Fold does not inherit the cycle's power-of-two width rule.
        let f = support::fixture(*profile, 9).unwrap();
        let k = profile.fold_arity;
        let mut pt = support::test_tape(k);
        let (proof, expected, witness) = prove(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.witness,
            &f.fresh_commitments,
            &f.fresh_witnesses,
            &mut pt,
        )
        .unwrap();
        let mut vt = support::test_tape(k);
        let output = verify(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.fresh_commitments,
            &proof,
            &mut vt,
        )
        .unwrap();
        assert_eq!(output, expected);
        assert_eq!(pt.events(), vt.events());
        assert_eq!(pt.remaining(), 0);
        support::check_output(&f, &output, &witness).unwrap();
        assert!(proof.quotients.iter().any(|q| !q.terms.is_empty()));
        assert_eq!(proof.f_coefficients.len(), 3);
        let labels: Vec<_> = pt.events().iter().map(|e| e.label).collect();
        assert_eq!(
            &labels[..5],
            &[
                "fold/context",
                "fold/delta",
                "fold/F",
                "fold/alpha",
                "fold/K"
            ]
        );
        assert!(labels[5..].iter().all(|l| *l == "fold/y"));

        let ctx = &f.params.ring;
        let mut replay = support::test_tape(k);
        let delta = replay.challenge_ring("delta").unwrap();
        let alpha = replay.challenge_ring("alpha").unwrap();
        for j in 0..3 {
            let expected = ctx
                .add(
                    &f.incoming.beta[j],
                    &ctx.mul(&alpha, &ctx.pow(&delta, 1 << j).unwrap()).unwrap(),
                )
                .unwrap();
            assert_eq!(output.beta[j], expected);
        }
        let mut polynomial = vec![f.incoming.error.clone()];
        polynomial.extend_from_slice(&proof.f_coefficients);
        let actual = weighted_evaluation(
            ctx,
            &output.beta,
            &f.relation
                .evaluate(ctx, &embed_witness(ctx, &f.witness).unwrap())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            evaluate_univariate(ctx, &polynomial, &alpha).unwrap(),
            actual
        );
    }
}

#[test]
fn altered_inputs_are_rejected_before_challenges() {
    let mut f = support::fixture(PAPER_PROFILES[1], 5).unwrap();
    let original = f.incoming.error.clone();
    f.incoming.error = f.params.ring.add(&original, &f.params.ring.one()).unwrap();
    let mut t = support::test_tape(2);
    assert!(prove(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.witness,
        &f.fresh_commitments,
        &f.fresh_witnesses,
        &mut t
    )
    .is_err());
    assert_eq!(t.remaining(), 4);
    f.incoming.error = original;
    let nonzero = f.fresh_witnesses[0][4]
        .iter()
        .position(|v| *v != 0)
        .unwrap();
    f.fresh_witnesses[0][4][nonzero] = -f.fresh_witnesses[0][4][nonzero];
    f.fresh_commitments[0] = f.key.commit(&f.params.ring, &f.fresh_witnesses[0]).unwrap();
    assert!(prove(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.witness,
        &f.fresh_commitments,
        &f.fresh_witnesses,
        &mut t
    )
    .is_err());
    assert_eq!(t.remaining(), 4);
}

#[test]
fn altered_polynomial_is_detected_by_independent_output_equation() {
    let f = support::fixture(PAPER_PROFILES[2], 5).unwrap();
    let (mut proof, _, witness) = prove(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.witness,
        &f.fresh_commitments,
        &f.fresh_witnesses,
        &mut support::test_tape(3),
    )
    .unwrap();
    let ctx = &f.params.ring;
    proof.f_coefficients[0] = ctx.add(&proof.f_coefficients[0], &ctx.one()).unwrap();
    let output = verify(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.fresh_commitments,
        &proof,
        &mut support::test_tape(3),
    )
    .unwrap();
    // Figure2 returns a pending accumulator; immediate acceptance is not a
    // terminal proof. The actual folded witness fails the altered equation.
    assert!(support::check_output(&f, &output, &witness).is_err());
}

#[test]
fn degree_five_quotients_work_for_all_arities_at_paper_moduli() {
    for profile in &PAPER_PROFILES[6..9] {
        let mut p = profile.protocol_params().unwrap();
        p.witness_width = 1;
        p.commitment_rank = 1; // Scaled algebraic test, not a security profile.
        let ctx = &p.ring;
        let x = MultiPoly::variable(ctx, 1, 0).unwrap();
        let row = x.pow(ctx, 5).unwrap().sub(ctx, &x).unwrap();
        let relation = SparseRelation {
            width: 1,
            rows: (1..=8)
                .map(|i| row.scale(ctx, &ctx.constant(i)).unwrap())
                .collect(),
        };
        let key = CommitmentKey {
            rows: vec![vec![Ring((0..64).map(|i| ctx.q - 1 - i).collect())]],
        };
        let witness = vec![(0..64).map(|i| (i % 5) as i128 - 2).collect()];
        let beta = vec![ctx.constant(2), ctx.constant(3), ctx.constant(5)];
        let incoming = MainAccumulator {
            commitment: key.commit(ctx, &witness).unwrap(),
            error: weighted_evaluation(
                ctx,
                &beta,
                &relation
                    .evaluate(ctx, &embed_witness(ctx, &witness).unwrap())
                    .unwrap(),
            )
            .unwrap(),
            beta,
        };
        let fresh: Vec<_> = (0..p.fold_arity)
            .map(|j| {
                let mut r = vec![0; 64];
                r[0] = (j % 2) as i128;
                vec![r]
            })
            .collect();
        let commitments = fresh
            .iter()
            .map(|w| key.commit(ctx, w).unwrap())
            .collect::<Vec<_>>();
        let (proof, expected, output_witness) = prove(
            &p,
            &key,
            &relation,
            &incoming,
            &witness,
            &commitments,
            &fresh,
            &mut support::test_tape(p.fold_arity),
        )
        .unwrap();
        assert_eq!(
            verify(
                &p,
                &key,
                &relation,
                &incoming,
                &commitments,
                &proof,
                &mut support::test_tape(p.fold_arity)
            )
            .unwrap(),
            expected
        );
        assert_eq!(
            key.commit(ctx, &output_witness).unwrap(),
            expected.commitment
        );
        assert_eq!(
            weighted_evaluation(
                ctx,
                &expected.beta,
                &relation
                    .evaluate(ctx, &embed_witness(ctx, &output_witness).unwrap())
                    .unwrap()
            )
            .unwrap(),
            expected.error
        );
        assert!(proof.quotients.iter().all(|q| q.degree() <= 3));
        assert!(proof.quotients.iter().any(|q| q.degree() == 3));
    }
}
