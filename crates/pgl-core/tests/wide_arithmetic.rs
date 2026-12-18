use pgl_core::{paper_params::*, *};

// Bit-serial reference: no products of residues and no production mul_mod.
fn reference(mut a: u128, mut b: u128, q: u128) -> u128 {
    let mut out = 0;
    while b != 0 {
        if b & 1 != 0 {
            out = (out + a) % q;
        }
        a = (2 * a) % q;
        b >>= 1;
    }
    out
}

#[test]
fn full_width_products_and_inverses_match_independent_arithmetic() {
    for q in [Q70, Q74] {
        let ctx = RingContext::new(q, 64).unwrap();
        let boundaries = [0, 1, 2, (1 << 64) - 1, 1 << 64, q / 2, q - 2, q - 1];
        for a in boundaries {
            for b in boundaries {
                assert_eq!(ctx.fmul(a, b), reference(a, b, q));
                assert_eq!(ctx.fadd(a, b), (a + b) % q);
                assert_eq!(ctx.fsub(a, b), (a + q - b) % q);
            }
        }
        let mut seed = 0x1234_5678_9abc_def0u128;
        for _ in 0..256 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let a = seed % q;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let b = seed % q;
            assert_eq!(ctx.fmul(a, b), reference(a, b, q));
        }
        for a in [1, 2, 17, q / 2, q - 2, q - 1] {
            assert_eq!(reference(a, ctx.finv(a).unwrap(), q), 1);
        }
        assert!(ctx.finv(q).is_err());
        assert!(ctx.validate(&Ring(vec![q; 64])).is_err());
        let signed: Vec<_> = (0..64)
            .map(|i| (i as i128 - 32) * 1_000_000_000_000)
            .collect();
        assert_eq!(
            ctx.centered(&ctx.from_integer(&signed).unwrap()).unwrap(),
            signed
        );
    }
    assert!(RingContext::new(Q70 - 2, 64).is_err());
    assert!(RingContext::new(Q74 + 64, 64).is_err());
}

#[test]
fn degree_64_negacyclic_product_matches_exact_coefficient_reference() {
    for q in [Q70, Q74] {
        let ctx = RingContext::new(q, 64).unwrap();
        let a = Ring((0..64).map(|i| q - 1 - i * 123456789012345).collect());
        let b = Ring((0..64).map(|i| (q / 3 + i * 987654321123456) % q).collect());
        let mut expected = vec![0; 64];
        for (i, &x) in a.0.iter().enumerate() {
            for (j, &y) in b.0.iter().enumerate() {
                let z = reference(x, y, q);
                let index = (i + j) % 64;
                expected[index] = if i + j < 64 {
                    (expected[index] + z) % q
                } else {
                    (expected[index] + q - z) % q
                };
            }
        }
        assert_eq!(ctx.mul(&a, &b).unwrap(), Ring(expected));
        let mut x = ctx.zero();
        x.0[1] = 1;
        assert_eq!(ctx.pow(&x, 64).unwrap(), ctx.constant(-1));
    }
}

#[test]
fn scalar_transcript_encoding_retains_bits_above_64() {
    let small = encode_scalars(&[7]);
    let large = encode_scalars(&[(1 << 70) + 7]);
    assert_eq!(large.len(), 8 + 16);
    assert_ne!(small, large);
    assert_eq!(&large[8..], &((1u128 << 70) + 7).to_le_bytes());
}

#[test]
fn standalone_fold_ignores_boot_range_and_horizon_fields() {
    let mut p = PAPER_PROFILES[0].protocol_params().unwrap();
    p.witness_width = 3;
    p.boot_arity = 0;
    p.base = 0;
    p.max_cycles = 0;
    p.validate_fold().unwrap();
    assert!(p.validate().is_err());
    p.folded_bound -= 1;
    assert!(p.validate_fold().is_err());
}
