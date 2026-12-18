use pgl_core::{
    crt_field::{CrtField, FieldElement},
    paper_params::{Q70, Q74},
    Ring, RingContext,
};

fn residue(ctx: &RingContext, value: &Ring, root: u128) -> FieldElement {
    let mut out = [0; 4];
    for (i, &coefficient) in value.0.iter().enumerate() {
        out[i % 4] = ctx.fadd(
            out[i % 4],
            ctx.fmul(coefficient, ctx.fpow(root, (i / 4) as u128)),
        );
    }
    out
}

fn field_power(field: &CrtField, mut a: FieldElement, mut exponent: u128) -> FieldElement {
    let mut out = [1, 0, 0, 0];
    while exponent != 0 {
        if exponent & 1 == 1 {
            out = field.field_mul(&out, &a).unwrap();
        }
        a = field.field_mul(&a, &a).unwrap();
        exponent >>= 1;
    }
    out
}

#[test]
fn factors_and_crt_idempotents_match_the_selected_ring() {
    for q in [Q70, Q74] {
        let ctx = RingContext::new(q, 64).unwrap();
        let field = CrtField::new(&ctx).unwrap();
        assert_eq!(
            field.omega(),
            if q == Q70 {
                475098364382142332676
            } else {
                13031999781030309813689
            }
        );
        assert_eq!(ctx.fpow(field.omega(), 16), q - 1);
        assert_eq!(ctx.fpow(field.omega(), 32), 1);
        // Every root of X^4-r_i has order128. Its Frobenius orbit has length4
        // because ord_128(q)=4; therefore these quartics are irreducible.
        for power in 1..4 {
            assert_ne!((q % 128).pow(power) % 128, 1);
        }
        assert_eq!((q % 128).pow(4) % 128, 1);
        let mut polynomial = vec![1];
        let mut sum = ctx.zero();
        for (i, &root) in field.factor_roots().iter().enumerate() {
            assert_eq!(ctx.fpow(root, 16), q - 1);
            let mut next = vec![0; polynomial.len() + 4];
            for (j, &coefficient) in polynomial.iter().enumerate() {
                next[j] = ctx.fsub(next[j], ctx.fmul(coefficient, root));
                next[j + 4] = ctx.fadd(next[j + 4], coefficient);
            }
            polynomial = next;
            let idempotent = &field.idempotents()[i];
            sum = ctx.add(&sum, idempotent).unwrap();
            assert_eq!(ctx.mul(idempotent, idempotent).unwrap(), *idempotent);
            for (j, &other_root) in field.factor_roots().iter().enumerate() {
                assert_eq!(
                    residue(&ctx, idempotent, other_root),
                    [u128::from(i == j), 0, 0, 0]
                );
                if i != j {
                    assert_eq!(
                        ctx.mul(idempotent, &field.idempotents()[j]).unwrap(),
                        ctx.zero()
                    );
                }
            }
        }
        let mut expected = vec![0; 65];
        expected[0] = 1;
        expected[64] = 1;
        assert_eq!(polynomial, expected);
        assert_eq!(sum, ctx.one());
    }
}

#[test]
fn diagonal_generator_and_embedding_agree_in_every_component() {
    for q in [Q70, Q74] {
        let ctx = RingContext::new(q, 64).unwrap();
        let field = CrtField::new(&ctx).unwrap();
        assert_eq!(
            ctx.pow(field.generator(), 4).unwrap(),
            ctx.scale(&ctx.one(), field.omega()).unwrap()
        );
        assert_eq!(field.embed(&[0, 0, 0, 0]).unwrap(), ctx.zero());
        assert_eq!(field.embed(&[1, 0, 0, 0]).unwrap(), ctx.one());
        let element = [q - 1, 2, q - 3, 4];
        let embedded = field.embed(&element).unwrap();
        for (i, &root) in field.factor_roots().iter().enumerate() {
            let inverse = (1usize..128).find(|a| (2 * i + 1) * a % 128 == 1).unwrap();
            let mut expected = [0; 4];
            for (j, &coefficient) in element.iter().enumerate() {
                let power = j * inverse;
                expected[power % 4] = ctx.fadd(
                    expected[power % 4],
                    ctx.fmul(coefficient, ctx.fpow(root, (power / 4) as u128)),
                );
            }
            assert_eq!(residue(&ctx, &embedded, root), expected);
        }
        assert_eq!(field.decode(&embedded).unwrap(), element);
        let mut not_diagonal = embedded.clone();
        not_diagonal = ctx.add(&not_diagonal, &field.idempotents()[0]).unwrap();
        assert!(!field.contains(&not_diagonal));
        assert!(field.decode(&not_diagonal).is_err());
    }
}

#[test]
fn field_operations_and_nonzero_difference_inverses_survive_embedding() {
    for q in [Q70, Q74] {
        let ctx = RingContext::new(q, 64).unwrap();
        let field = CrtField::new(&ctx).unwrap();
        let mut seed = 0x65b3_198d_f2a7_4e30_8d23u128;
        for round in 0..16 {
            let mut a = [0; 4];
            let mut b = [0; 4];
            for coefficient in a.iter_mut().chain(&mut b) {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                *coefficient = seed % q;
            }
            if round == 0 {
                a = [0, 0, 0, 1];
                b = [1, 0, 0, 0];
            }
            let ea = field.embed(&a).unwrap();
            let eb = field.embed(&b).unwrap();
            let sum = std::array::from_fn(|i| ctx.fadd(a[i], b[i]));
            assert_eq!(ctx.add(&ea, &eb).unwrap(), field.embed(&sum).unwrap());
            assert_eq!(
                ctx.mul(&ea, &eb).unwrap(),
                field.embed(&field.field_mul(&a, &b).unwrap()).unwrap()
            );
            assert_eq!(field.decode(&ea).unwrap(), a);
            assert_ne!(ea, eb);
            let difference = std::array::from_fn(|i| ctx.fsub(a[i], b[i]));
            let inverse = field.inverse(&difference).unwrap();
            assert_eq!(
                field.field_mul(&difference, &inverse).unwrap(),
                [1, 0, 0, 0]
            );
            assert_eq!(
                ctx.mul(&ctx.sub(&ea, &eb).unwrap(), &field.embed(&inverse).unwrap())
                    .unwrap(),
                ctx.one()
            );
        }
        let z = [0, 1, 0, 0];
        let zq = field_power(&field, z, q);
        let zq2 = field_power(&field, zq, q);
        let zq3 = field_power(&field, zq2, q);
        assert_ne!(zq, z);
        assert_ne!(zq2, z);
        assert_eq!(field_power(&field, zq3, q), z);
    }
}

#[test]
fn malformed_elements_and_unsupported_domains_are_rejected() {
    let ctx = RingContext::new(Q70, 64).unwrap();
    let field = CrtField::new(&ctx).unwrap();
    assert!(field.embed(&[Q70, 0, 0, 0]).is_err());
    assert!(field.field_mul(&[0, 0, 0, 0], &[0, 0, Q70, 0]).is_err());
    assert!(field.inverse(&[0, 0, 0, 0]).is_err());
    assert!(field.inverse(&[0, 0, Q70, 0]).is_err());
    assert!(!field.contains(&Ring(vec![0; 63])));
    assert!(!field.contains(&Ring(vec![Q70; 64])));
    assert!(CrtField::new(&RingContext::new(97, 64).unwrap()).is_err());
    assert!(CrtField::new(&RingContext::new(Q70, 32).unwrap()).is_err());
}
