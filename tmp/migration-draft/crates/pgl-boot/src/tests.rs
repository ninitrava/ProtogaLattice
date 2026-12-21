use super::*;
use pgl_core::*;
use pgl_fold::evaluate_quotients;

fn fixture(
    degree: usize,
) -> (
    ProtocolParams,
    CommitmentKey,
    SparseRelation,
    MainAccumulator,
    Witness,
) {
    let ring = RingContext::new(97, 4).unwrap();
    let params = ProtocolParams {
        ring,
        witness_width: 1,
        commitment_rank: 1,
        fold_arity: 2,
        boot_arity: 2,
        relation_degree: degree,
        fresh_bound: 1,
        main_bound: 9,
        folded_bound: 13,
        base: 4,
        challenge_l1_bound: 1,
        max_cycles: 2,
    };
    let ctx = &params.ring;
    let key = CommitmentKey {
        rows: vec![vec![ctx.from_integer(&[2, 1, -1, 0]).unwrap()]],
    };
    let x = MultiPoly::variable(ctx, 1, 0).unwrap();
    let mut high = MultiPoly::constant(1, ctx.one());
    for _ in 0..degree {
        high = high.mul(ctx, &x).unwrap();
    }
    let relation = SparseRelation {
        width: 1,
        rows: vec![high.sub(ctx, &x).unwrap()],
    };
    let w = vec![vec![-13, 0, 0, 0]];
    let error = relation
        .evaluate(ctx, &embed_witness(ctx, &w).unwrap())
        .unwrap()[0]
        .clone();
    let incoming = MainAccumulator {
        commitment: key.commit(ctx, &w).unwrap(),
        beta: vec![],
        error,
    };
    (params, key, relation, incoming, w)
}

fn tape() -> ScriptedTranscript {
    ScriptedTranscript::new(vec![
        Challenge::Small(vec![0, 1, 0, 0]),
        Challenge::Small(vec![-1, 0, 0, 0]),
    ])
}

#[test]
fn quadratic_and_degree_five_bootstraps_preserve_the_exact_equation() {
    for degree in [2, 5] {
        let (params, key, relation, incoming, w) = fixture(degree);
        let mut pt = tape();
        let (proof, out, w_out) = prove(&params, &key, &relation, &incoming, &w, &mut pt).unwrap();
        let mut vt = tape();
        assert_eq!(
            verify(&params, &key, &relation, &incoming, &proof, &mut vt).unwrap(),
            out
        );
        assert_eq!(pt.events(), vt.events());
        assert_eq!(pt.remaining(), 0);
        assert_eq!(w_out, vec![vec![3, 2, 0, 0]]);
        assert_eq!(key.commit(&params.ring, &w_out).unwrap(), out.commitment);
        assert_eq!(
            relation
                .evaluate(&params.ring, &embed_witness(&params.ring, &w_out).unwrap())
                .unwrap()[0],
            out.error
        );
        assert!(proof.quotients.iter().any(|q| !q.terms.is_empty()));
    }
}

#[test]
fn signed_digits_recompose_and_reject_overflow() {
    let ctx = RingContext::new(97, 4).unwrap();
    let w = vec![vec![-13, 15, 0, -1]];
    let digits = decompose(&ctx, &w, 4, 2).unwrap();
    assert_eq!(digits[0], vec![vec![-1, 3, 0, -1]]);
    assert_eq!(digits[1], vec![vec![-3, 3, 0, 0]]);
    assert_eq!(
        combine_witnesses(&ctx, &[vec![1, 0, 0, 0], vec![4, 0, 0, 0]], &digits).unwrap(),
        w
    );
    assert!(decompose(&ctx, &vec![vec![16, 0, 0, 0]], 4, 2).is_err());
    assert!(decompose(&ctx, &vec![vec![i128::MIN, 0, 0, 0]], 4, 2).is_err());
}

#[test]
fn positive_bootstrap_correction_is_nonzero_and_checked() {
    let (params, key, relation, incoming, w) = fixture(2);
    let (proof, _, _) = prove(&params, &key, &relation, &incoming, &w, &mut tape()).unwrap();
    let ctx = &params.ring;
    let correction =
        evaluate_quotients(ctx, &proof.quotients, &[ctx.one(), ctx.constant(5)]).unwrap();
    assert_ne!(correction, ctx.zero());
    let linear = ctx
        .add(
            &proof.digit_evaluations[0],
            &ctx.mul(&ctx.constant(4), &proof.digit_evaluations[1])
                .unwrap(),
        )
        .unwrap();
    assert_eq!(ctx.add(&linear, &correction).unwrap(), incoming.error);
    assert_ne!(ctx.sub(&linear, &correction).unwrap(), incoming.error);
    let mut bad = proof.clone();
    bad.digit_evaluations[1] = ctx.add(&bad.digit_evaluations[1], &ctx.one()).unwrap();
    let mut vt = tape();
    assert!(verify(&params, &key, &relation, &incoming, &bad, &mut vt).is_err());
    assert_eq!(vt.remaining(), 2);
}

#[test]
fn malformed_commitment_degree_and_count_are_rejected_before_challenges() {
    let (params, key, relation, incoming, w) = fixture(2);
    let (proof, _, _) = prove(&params, &key, &relation, &incoming, &w, &mut tape()).unwrap();
    let mut bad_commitment = proof.clone();
    bad_commitment.digit_commitments[0].0[0] = params.ring.zero();
    let mut vt = tape();
    assert!(verify(
        &params,
        &key,
        &relation,
        &incoming,
        &bad_commitment,
        &mut vt
    )
    .is_err());
    assert_eq!(vt.remaining(), 2);
    let mut bad_degree = proof.clone();
    bad_degree.quotients[0] = MultiPoly::variable(&params.ring, 2, 0).unwrap();
    assert!(verify(
        &params,
        &key,
        &relation,
        &incoming,
        &bad_degree,
        &mut tape()
    )
    .is_err());
    let mut bad_count = proof;
    bad_count.digit_evaluations.pop();
    assert!(verify(&params, &key, &relation, &incoming, &bad_count, &mut tape()).is_err());
}
