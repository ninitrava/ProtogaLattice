use super::*;
use pgl_core::*;

fn fixture(
    k: usize,
    degree: usize,
) -> (
    ProtocolParams,
    CommitmentKey,
    SparseRelation,
    MainAccumulator,
    Witness,
    Vec<Commitment>,
    Vec<Witness>,
) {
    let ring = RingContext::new(97, 4).unwrap();
    let params = ProtocolParams {
        ring,
        witness_width: 1,
        commitment_rank: 1,
        fold_arity: k,
        boot_arity: 2,
        relation_degree: degree,
        fresh_bound: 1,
        main_bound: 9,
        folded_bound: 13,
        base: 4,
        challenge_l1_bound: 1,
        challenge_coefficient_bound: 1,
        max_cycles: 2,
    };
    let ctx = &params.ring;
    let key = CommitmentKey {
        rows: vec![vec![ctx.from_integer(&[2, 1, -1, 0]).unwrap()]],
    };
    let x = MultiPoly::variable(ctx, 1, 0).unwrap();
    let mut high = MultiPoly::constant(1, ctx.one());
    for _ in 0..degree - 1 {
        high = high.mul(ctx, &x).unwrap();
    }
    let f = high.mul(ctx, &x).unwrap().sub(ctx, &high).unwrap();
    let relation = SparseRelation {
        width: 1,
        rows: vec![f.clone(), f.scale(ctx, &ctx.constant(2)).unwrap()],
    };
    let w = vec![vec![2, 0, 0, 0]];
    let beta = vec![ctx.constant(3)];
    let error = weighted_evaluation(
        ctx,
        &beta,
        &relation
            .evaluate(ctx, &embed_witness(ctx, &w).unwrap())
            .unwrap(),
    )
    .unwrap();
    let incoming = MainAccumulator {
        commitment: key.commit(ctx, &w).unwrap(),
        beta,
        error,
    };
    let witnesses: Vec<_> = (0..k)
        .map(|i| vec![vec![if i % 2 == 0 { 1 } else { 0 }, 0, 0, 0]])
        .collect();
    let commitments = witnesses
        .iter()
        .map(|w| key.commit(ctx, w).unwrap())
        .collect();
    (params, key, relation, incoming, w, commitments, witnesses)
}

fn tape(k: usize) -> ScriptedTranscript {
    let mut challenges = vec![
        Challenge::Ring(Ring(vec![0, 1, 0, 0])),
        Challenge::Ring(Ring(vec![96, 0, 0, 0])),
    ];
    challenges.extend((0..k).map(|i| {
        Challenge::Small(if i % 2 == 0 {
            vec![0, 1, 0, 0]
        } else {
            vec![-1, 0, 0, 0]
        })
    }));
    ScriptedTranscript::new(challenges)
}

#[test]
fn quadratic_and_degree_five_multifold_preserve_the_exact_equation() {
    for (k, degree) in [(1, 2), (2, 5)] {
        let (params, key, relation, incoming, w, commitments, witnesses) = fixture(k, degree);
        let mut pt = tape(k);
        let (proof, output, w_out) = prove(
            &params,
            &key,
            &relation,
            &incoming,
            &w,
            &commitments,
            &witnesses,
            &mut pt,
        )
        .unwrap();
        let mut vt = tape(k);
        assert_eq!(
            verify(
                &params,
                &key,
                &relation,
                &incoming,
                &commitments,
                &proof,
                &mut vt
            )
            .unwrap(),
            output
        );
        assert_eq!(pt.events(), vt.events());
        assert_eq!(pt.remaining(), 0);
        assert_eq!(vt.remaining(), 0);
        assert_eq!(key.commit(&params.ring, &w_out).unwrap(), output.commitment);
        let values = relation
            .evaluate(&params.ring, &embed_witness(&params.ring, &w_out).unwrap())
            .unwrap();
        assert_eq!(
            weighted_evaluation(&params.ring, &output.beta, &values).unwrap(),
            output.error
        );
        assert!(proof.quotients.iter().any(|q| !q.terms.is_empty()));
        assert_eq!(proof.f_coefficients.len(), 1);
        assert_ne!(proof.f_coefficients[0], params.ring.zero());
    }
}

#[test]
fn honest_prover_rejects_false_fresh_input() {
    let (params, key, relation, incoming, w, _, mut witnesses) = fixture(1, 2);
    witnesses[0][0][0] = -1; // Within ternary bound, but f(-1)=2.
    let commitments = vec![key.commit(&params.ring, &witnesses[0]).unwrap()];
    let mut transcript = tape(1);
    assert!(matches!(
        prove(
            &params,
            &key,
            &relation,
            &incoming,
            &w,
            &commitments,
            &witnesses,
            &mut transcript
        ),
        Err(Error::InvalidProof(_))
    ));
    assert_eq!(transcript.remaining(), 3);
}

#[test]
fn oversized_degree_is_rejected_before_y_is_drawn() {
    let (params, key, relation, incoming, w, commitments, witnesses) = fixture(1, 2);
    let (mut proof, _, _) = prove(
        &params,
        &key,
        &relation,
        &incoming,
        &w,
        &commitments,
        &witnesses,
        &mut tape(1),
    )
    .unwrap();
    proof.quotients[0] = MultiPoly::variable(&params.ring, 1, 0).unwrap();
    let mut verifier = tape(1);
    assert!(matches!(
        verify(
            &params,
            &key,
            &relation,
            &incoming,
            &commitments,
            &proof,
            &mut verifier
        ),
        Err(Error::InvalidProof(_))
    ));
    assert_eq!(verifier.remaining(), 1);
}

#[test]
fn quotient_mutation_changes_pending_equation_without_claiming_immediate_rejection() {
    let (params, key, relation, incoming, w, commitments, witnesses) = fixture(1, 2);
    let (mut proof, expected, w_out) = prove(
        &params,
        &key,
        &relation,
        &incoming,
        &w,
        &commitments,
        &witnesses,
        &mut tape(1),
    )
    .unwrap();
    proof.quotients[0] = proof.quotients[0]
        .add(&params.ring, &MultiPoly::constant(1, params.ring.one()))
        .unwrap();
    let altered = verify(
        &params,
        &key,
        &relation,
        &incoming,
        &commitments,
        &proof,
        &mut tape(1),
    )
    .unwrap();
    assert_ne!(altered.error, expected.error);
    let rows = relation
        .evaluate(&params.ring, &embed_witness(&params.ring, &w_out).unwrap())
        .unwrap();
    assert_ne!(
        weighted_evaluation(&params.ring, &altered.beta, &rows).unwrap(),
        altered.error
    );
}

#[test]
fn canonical_division_certificates_and_reversed_orientation() {
    let ctx = RingContext::new(97, 4).unwrap();
    let y0 = MultiPoly::variable(&ctx, 2, 0).unwrap();
    let y1 = MultiPoly::variable(&ctx, 2, 1).unwrap();
    let one = MultiPoly::constant(2, ctx.one());
    let zs = [
        y0.mul(&ctx, &one.sub(&ctx, &y0).unwrap()).unwrap(),
        y0.mul(&ctx, &one.sub(&ctx, &y1).unwrap()).unwrap(),
        y1.mul(&ctx, &one.sub(&ctx, &y1).unwrap()).unwrap(),
    ];
    let p = zs[0]
        .mul(&ctx, &y1)
        .unwrap()
        .add(&ctx, &zs[1].scale(&ctx, &ctx.constant(5)).unwrap())
        .unwrap()
        .add(&ctx, &zs[2].mul(&ctx, &y0).unwrap())
        .unwrap();
    let q = divide_ideal(&ctx, &p).unwrap();
    validate_quotients(&ctx, &q, 2, 3).unwrap();
    let mut reconstructed = MultiPoly::zero(2);
    for (quotient, z) in q.iter().zip(&zs) {
        reconstructed = reconstructed
            .add(&ctx, &quotient.mul(&ctx, z).unwrap())
            .unwrap();
    }
    assert_eq!(p, reconstructed);
    assert!(divide_ideal(&ctx, &y1.mul(&ctx, &one.sub(&ctx, &y0).unwrap()).unwrap()).is_err());
}

#[test]
fn malformed_message_and_out_of_bound_challenge_are_rejected() {
    let (params, key, relation, incoming, w, commitments, witnesses) = fixture(1, 2);
    let (mut proof, _, _) = prove(
        &params,
        &key,
        &relation,
        &incoming,
        &w,
        &commitments,
        &witnesses,
        &mut tape(1),
    )
    .unwrap();
    proof.f_coefficients[0].0[0] = params.ring.q;
    assert!(verify(
        &params,
        &key,
        &relation,
        &incoming,
        &commitments,
        &proof,
        &mut tape(1)
    )
    .is_err());
    let mut bad = ScriptedTranscript::new(vec![
        Challenge::Ring(params.ring.one()),
        Challenge::Ring(params.ring.one()),
        Challenge::Small(vec![1, 1, 0, 0]),
    ]);
    assert!(matches!(
        prove(
            &params,
            &key,
            &relation,
            &incoming,
            &w,
            &commitments,
            &witnesses,
            &mut bad
        ),
        Err(Error::BoundExceeded(_))
    ));
}
