use pgl_core::*;
use std::collections::BTreeMap;

fn context() -> RingContext {
    RingContext::new(97, 4).unwrap()
}
fn poly(ctx: &RingContext, terms: &[(Vec<usize>, i128)], variables: usize) -> MultiPoly {
    MultiPoly {
        variables,
        terms: terms
            .iter()
            .map(|(e, c)| (e.clone(), ctx.constant(*c)))
            .collect(),
    }
}
#[test]
fn field_domain_and_canonical_encoding() {
    for q in [0, 1, 2, 9, 15, 341, 561, 1u128 << 32] {
        assert!(RingContext::new(q, 4).is_err());
    }
    for n in [0, 3, 6] {
        assert!(RingContext::new(97, n).is_err());
    }
    let ctx = RingContext::new(2_147_483_647, 4).unwrap();
    assert_eq!(ctx.fmul(ctx.q - 1, ctx.q - 1), 1);
    assert!(ctx.validate(&Ring(vec![ctx.q, 0, 0, 0])).is_err());
    assert!(ctx.validate(&Ring(vec![1])).is_err());
    for a in 1..100 {
        assert_eq!(ctx.fmul(a, ctx.finv(a).unwrap()), 1);
    }
    assert!(ctx.finv(0).is_err());
    assert!(ctx.finv(ctx.q).is_err());
}
#[test]
fn negacyclic_products_match_integer_reference() {
    let ctx = context();
    let x = Ring(vec![0, 1, 0, 0]);
    assert_eq!(ctx.pow(&x, 4).unwrap(), ctx.constant(-1));
    for seed in 0..50i128 {
        let a = vec![seed - 25, 3 - seed, seed * 2 - 19, 17 - seed];
        let b = vec![8 - seed, seed * 3 - 11, 4, seed - 37];
        // Independent double sum for each negacyclic output coefficient.
        let expected = (0..4)
            .map(|k| {
                (0..4)
                    .map(|i| {
                        (0..4)
                            .filter(|&j| (i + j) % 4 == k)
                            .map(|j| if i + j < 4 { a[i] * b[j] } else { -a[i] * b[j] })
                            .sum::<i128>()
                    })
                    .sum::<i128>()
            })
            .collect::<Vec<_>>();
        let got = ctx
            .mul(
                &ctx.from_integer(&a).unwrap(),
                &ctx.from_integer(&b).unwrap(),
            )
            .unwrap();
        assert_eq!(got, ctx.from_integer(&expected).unwrap());
        assert_eq!(integer_mul(&ctx, &a, &b).unwrap(), expected);
    }
    let w = vec![vec![100, 0, 0, 0]];
    assert_eq!(witness_norm(&w).unwrap(), 100);
    assert_eq!(
        ctx.centered(&embed_witness(&ctx, &w).unwrap()[0]).unwrap()[0],
        3
    );
}
#[test]
fn integer_overflow_and_challenge_bounds_are_errors() {
    let ctx = context();
    assert_eq!(
        witness_norm(&vec![vec![i128::MIN]]),
        Err(Error::ArithmeticOverflow)
    );
    assert_eq!(
        integer_mul(&ctx, &[i128::MAX, 0, 0, 0], &[2, 0, 0, 0]),
        Err(Error::ArithmeticOverflow)
    );
    assert_eq!(
        combine_witnesses(
            &ctx,
            &[vec![1, 0, 0, 0], vec![1, 0, 0, 0]],
            &[vec![vec![i128::MAX, 0, 0, 0]], vec![vec![1, 0, 0, 0]]]
        ),
        Err(Error::ArithmeticOverflow)
    );
    validate_small(&ctx, &vec![1, -2, 0, 1], 4).unwrap();
    assert!(validate_small(&ctx, &vec![1, -2, 0, 1], 3).is_err());
    assert!(validate_small(&ctx, &vec![0], 3).is_err());
    assert!(pad_witness(&ctx, &vec![vec![0; 4]; 2], 1).is_err());
}
#[test]
fn commitment_homomorphism_and_prefix() {
    let ctx = context();
    let key = CommitmentKey {
        rows: vec![
            vec![ctx.constant(2), Ring(vec![1, 2, 3, 4])],
            vec![ctx.one(), ctx.constant(-2)],
        ],
    };
    let w1 = vec![vec![1, 2, 0, 0], vec![0, 0, -1, 0]];
    let w2 = vec![vec![0, 1, 0, 1], vec![3, 0, 0, 0]];
    let c = vec![vec![0, 1, 0, 0], vec![-1, 0, 1, 0]];
    let combined = combine_witnesses(&ctx, &c, &[w1.clone(), w2.clone()]).unwrap();
    let commitments = vec![
        key.commit(&ctx, &w1).unwrap(),
        key.commit(&ctx, &w2).unwrap(),
    ];
    assert_eq!(
        key.commit(&ctx, &combined).unwrap(),
        combine_commitments(&ctx, &embed_witness(&ctx, &c).unwrap(), &commitments).unwrap()
    );
    let mut extended = key.clone();
    for row in &mut extended.rows {
        row.push(ctx.constant(7));
    }
    extended.ensure_prefix(&key).unwrap();
    assert_eq!(extended.commit_padded(&ctx, &w1).unwrap(), commitments[0]);
    assert!(extended.commit(&ctx, &w1).is_err());
    assert!(key
        .commit_padded(&ctx, &pad_witness(&ctx, &w1, 3).unwrap())
        .is_err());
    assert_eq!(
        extended
            .commit(&ctx, &pad_witness(&ctx, &w1, 3).unwrap())
            .unwrap(),
        commitments[0]
    );
    extended.rows[1][0] = ctx.zero();
    assert!(extended.ensure_prefix(&key).is_err());
    let ragged = CommitmentKey {
        rows: vec![vec![ctx.one()], vec![]],
    };
    assert!(ragged.validate(&ctx).is_err());
}
#[test]
fn polynomial_substitution_and_degree_boundaries() {
    let ctx = context();
    let f = poly(
        &ctx,
        &[(vec![2, 1], 3), (vec![0, 1], -5), (vec![0, 0], 7)],
        2,
    );
    let x = MultiPoly::variable(&ctx, 2, 0).unwrap();
    let y = MultiPoly::variable(&ctx, 2, 1).unwrap();
    let affine = vec![
        x.add(&ctx, &y).unwrap(),
        x.scale(&ctx, &Ring(vec![0, 1, 0, 0]))
            .unwrap()
            .sub(&ctx, &MultiPoly::constant(2, ctx.one()))
            .unwrap(),
    ];
    let composed = f.compose(&ctx, &affine).unwrap();
    for a in 0..7 {
        for b in 0..7 {
            let point = [ctx.constant(a), ctx.constant(b)];
            let w = affine
                .iter()
                .map(|p| p.evaluate(&ctx, &point).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(
                composed.evaluate(&ctx, &point).unwrap(),
                f.evaluate(&ctx, &w).unwrap()
            );
        }
    }
    assert_eq!(f.degree(), 3);
    assert!(f.sub(&ctx, &f).unwrap().terms.is_empty());
    let invalid = MultiPoly {
        variables: 2,
        terms: BTreeMap::from([(vec![1], ctx.one())]),
    };
    assert!(invalid.validate(&ctx).is_err());
    let overflow = poly(&ctx, &[(vec![usize::MAX, 1], 1)], 2);
    assert_eq!(overflow.validate(&ctx), Err(Error::ArithmeticOverflow));
    let maximum = poly(&ctx, &[(vec![usize::MAX, 0], 1)], 2);
    assert_eq!(maximum.mul(&ctx, &x), Err(Error::ArithmeticOverflow));
}
#[test]
fn weighted_rows_use_most_significant_bit_first() {
    let ctx = context();
    let beta = vec![ctx.constant(2), ctx.constant(3)];
    let rows = [1, 4, 7, 9].map(|v| ctx.constant(v));
    assert_eq!(
        weighted_evaluation(&ctx, &beta, &rows).unwrap(),
        ctx.constant(1 + 3 * 4 + 2 * 7 + 6 * 9)
    );
    assert_eq!(
        weighted_evaluation(&ctx, &beta, &rows[..3]).unwrap(),
        ctx.constant(1 + 3 * 4 + 2 * 7)
    );
    let polys = rows
        .iter()
        .map(|r| MultiPoly::constant(1, r.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        weighted_polynomial(&ctx, &beta, &polys)
            .unwrap()
            .evaluate(&ctx, &[ctx.constant(11)])
            .unwrap(),
        weighted_evaluation(&ctx, &beta, &rows).unwrap()
    );
    assert!(weighted_evaluation(&ctx, &beta[..1], &rows).is_err());
}
#[test]
fn mle_and_coefficient_identity_match_boolean_sum() {
    let ctx = context();
    let table = (0..8u128)
        .map(|i| Ring(vec![i, 2 * i + 1, 3 * i + 2, 4 * i + 3]))
        .collect::<Vec<_>>();
    let point = [5, 9, 17];
    let mut sum = ctx.zero();
    for (i, value) in table.iter().enumerate() {
        let bits = (0..3)
            .map(|j| ((i >> (2 - j)) & 1) as u128)
            .collect::<Vec<_>>();
        sum = ctx
            .add(
                &sum,
                &ctx.scale(value, equality(&ctx, &point, &bits).unwrap())
                    .unwrap(),
            )
            .unwrap();
    }
    assert_eq!(mle_ring(&ctx, &table, &point).unwrap(), sum);
    let r2 = [4, 8];
    let full_point = [5, 9, 17, 4, 8];
    let flat = table.iter().flat_map(|r| r.0.clone()).collect::<Vec<_>>();
    assert_eq!(
        mle_scalar(&ctx, &flat, &full_point).unwrap(),
        mle_scalar(&ctx, &sum.0, &r2).unwrap()
    );
    assert!(mle_ring(&ctx, &table[..7], &point).is_err());
    assert!(mle_scalar(&ctx, &[97], &[]).is_err());
    assert_eq!(mle_scalar(&ctx, &[42], &[]).unwrap(), 42);
}
#[test]
fn line_polynomial_agrees_at_every_field_point() {
    let ctx = context();
    let table = (0..8)
        .map(|i| Ring(vec![i, 2 * i, 3 * i, 4 * i]))
        .collect::<Vec<_>>();
    let a = [2, 5, 11];
    let b = [7, 13, 19];
    let g = line_polynomial(&ctx, &table, &a, &b).unwrap();
    assert_eq!(g.len(), 4);
    for alpha in 0..ctx.q {
        let point = a
            .iter()
            .zip(b)
            .map(|(&x, y)| ctx.fadd(x, ctx.fmul(alpha, ctx.fsub(y, x))))
            .collect::<Vec<_>>();
        assert_eq!(
            evaluate_univariate(&ctx, &g, &ctx.constant(alpha as i128)).unwrap(),
            mle_ring(&ctx, &table, &point).unwrap()
        );
    }
}
#[test]
fn params_check_integer_cycle_inequalities() {
    let params = ProtocolParams {
        ring: RingContext::new(65537, 4).unwrap(),
        witness_width: 2,
        commitment_rank: 2,
        fold_arity: 2,
        boot_arity: 2,
        relation_degree: 2,
        fresh_bound: 1,
        main_bound: 66,
        folded_bound: 139,
        base: 12,
        challenge_l1_bound: 2,
        challenge_coefficient_bound: 2,
        max_cycles: 5,
    };
    params.validate().unwrap();
    assert_eq!(params.delta().unwrap(), 2 * (1 + 66 + 139 + 2));
    let mut bad = params.clone();
    bad.folded_bound = 138;
    assert!(bad.validate().is_err());
    bad = params.clone();
    bad.main_bound = 65;
    assert!(bad.validate().is_err());
    bad = params.clone();
    bad.base = 13;
    assert!(bad.validate().is_err());
    bad = params.clone();
    bad.max_cycles = 0;
    assert!(bad.validate().is_err());
    bad = params;
    bad.fresh_bound = 2;
    assert!(bad.validate().is_err());
}
#[test]
fn transcript_challenge_types_and_frames_are_unambiguous() {
    let tape = vec![Challenge::Small(vec![1, 0]), Challenge::Scalar(7)];
    let mut a = ScriptedTranscript::new(tape.clone());
    let mut b = ScriptedTranscript::new(tape);
    a.absorb("ab", b"c").unwrap();
    b.absorb("a", b"bc").unwrap();
    assert_ne!(a.events(), b.events());
    assert!(a.challenge_scalar("small").is_err());
    assert_eq!(a.remaining(), 2);
    assert_eq!(a.challenge_small("small").unwrap(), vec![1, 0]);
    assert_eq!(a.challenge_scalar("scalar").unwrap(), 7);
    assert_eq!(a.remaining(), 0);
    assert!(a.challenge_scalar("empty").is_err());
    assert_ne!(
        encode_rings(&[Ring(vec![1]), Ring(vec![2])]),
        encode_rings(&[Ring(vec![1, 2])])
    );
}
