use pgl_core::r1cs::{MultiplicationCircuit, MultiplyGate, R1csRelation, R1csRow, SparseTerm};
use pgl_core::{embed_witness, witness_norm, MultiPoly, Relation, Ring, RingContext};

fn term(column: usize, coefficient: u128) -> SparseTerm {
    SparseTerm {
        column,
        coefficient,
    }
}

fn explicit_relation() -> R1csRelation {
    R1csRelation {
        width: 3,
        rows: vec![R1csRow {
            a: vec![term(0, 2), term(2, 3)],
            b: vec![term(1, 1)],
            c: vec![term(0, 5), term(2, 1)],
        }],
    }
}

#[test]
fn generated_multiplication_circuit_has_nonconstant_ternary_witness() {
    let ctx = RingContext::new(97, 4).unwrap();
    let circuit = MultiplicationCircuit::repeated_squaring(4).unwrap();
    let relation = circuit.compile(&ctx).unwrap();
    let witness = circuit
        .witness(&ctx, &[ctx.from_integer(&[0, 1, 0, 0]).unwrap()])
        .unwrap();
    // X -> X^2 -> X^4=-1 -> 1 -> 1 in Z[X]/(X^4+1).
    assert_eq!(
        witness,
        vec![
            vec![0, 1, 0, 0],
            vec![0, 0, 1, 0],
            vec![-1, 0, 0, 0],
            vec![1, 0, 0, 0],
            vec![1, 0, 0, 0],
        ]
    );
    assert_eq!(witness_norm(&witness).unwrap(), 1);
    assert_eq!(
        relation
            .evaluate(&ctx, &embed_witness(&ctx, &witness).unwrap())
            .unwrap(),
        vec![ctx.zero(); 4]
    );
    assert_eq!(relation.witness_width(), 5);
    assert_eq!(relation.row_count(), 4);
    let mut changed = witness.clone();
    changed[2][0] = 0;
    assert!(relation
        .evaluate(&ctx, &embed_witness(&ctx, &changed).unwrap())
        .unwrap()
        .iter()
        .any(|r| r != &ctx.zero()));
}

#[test]
fn explicit_matrices_match_the_declared_equation_and_preserve_zero() {
    let ctx = RingContext::new(97, 4).unwrap();
    let relation = explicit_relation();
    let w = [
        ctx.from_integer(&[1, 2, -1, 0]).unwrap(),
        ctx.from_integer(&[0, 1, 1, 0]).unwrap(),
        ctx.from_integer(&[2, -3, 0, 1]).unwrap(),
    ];
    let expected = ctx
        .sub(
            &ctx.mul(
                &ctx.add(&ctx.scale(&w[0], 2).unwrap(), &ctx.scale(&w[2], 3).unwrap())
                    .unwrap(),
                &w[1],
            )
            .unwrap(),
            &ctx.add(&ctx.scale(&w[0], 5).unwrap(), &w[2]).unwrap(),
        )
        .unwrap();
    assert_eq!(relation.evaluate(&ctx, &w).unwrap(), vec![expected.clone()]);
    assert_eq!(relation.evaluate_row(&ctx, 0, &w).unwrap(), expected);
    assert_eq!(
        relation.evaluate(&ctx, &vec![ctx.zero(); 3]).unwrap(),
        vec![ctx.zero()]
    );
}

#[test]
fn affine_compilation_commutes_with_ring_evaluation() {
    let ctx = RingContext::new(97, 4).unwrap();
    let relation = explicit_relation();
    let y0 = MultiPoly::variable(&ctx, 2, 0).unwrap();
    let y1 = MultiPoly::variable(&ctx, 2, 1).unwrap();
    let a = ctx.from_integer(&[0, 1, 0, -1]).unwrap();
    let w = [
        y0.scale(&ctx, &a)
            .unwrap()
            .add(&ctx, &MultiPoly::constant(2, ctx.constant(3)))
            .unwrap(),
        y0.add(&ctx, &y1).unwrap(),
        y1.scale(&ctx, &ctx.constant(2))
            .unwrap()
            .sub(&ctx, &y0)
            .unwrap(),
    ];
    let polynomial = relation.evaluate_affine(&ctx, &w).unwrap();
    assert_eq!(
        polynomial[0],
        relation.evaluate_affine_row(&ctx, 0, &w).unwrap()
    );
    for (x, y) in [(0, 0), (1, 2), (5, 6), (-1, 3)] {
        let point = [
            ctx.from_integer(&[x, 1, 0, 0]).unwrap(),
            ctx.from_integer(&[y, 0, 1, 0]).unwrap(),
        ];
        let evaluated: Vec<Ring> = w
            .iter()
            .map(|p| p.evaluate(&ctx, &point).unwrap())
            .collect();
        assert_eq!(
            polynomial[0].evaluate(&ctx, &point).unwrap(),
            relation.evaluate(&ctx, &evaluated).unwrap()[0]
        );
    }
}

#[test]
fn malformed_matrices_witnesses_and_circuits_fail_without_panicking() {
    let ctx = RingContext::new(97, 4).unwrap();
    let mut relation = explicit_relation();
    assert!(relation.evaluate(&ctx, &[ctx.zero()]).is_err());
    let mut witness = vec![ctx.zero(); 3];
    witness[0].0[0] = ctx.q;
    assert!(relation.evaluate(&ctx, &witness).is_err());
    assert!(relation
        .evaluate_row(&ctx, 1, &vec![ctx.zero(); 3])
        .is_err());
    relation.rows[0].a[0].coefficient = ctx.q;
    assert!(relation.validate(&ctx).is_err());
    relation = explicit_relation();
    relation.rows[0].a.push(term(2, 1));
    assert!(relation.validate(&ctx).is_err());
    relation = explicit_relation();
    relation.rows[0].b[0].column = 3;
    assert!(relation.validate(&ctx).is_err());
    relation = explicit_relation();
    relation.rows[0].a[0].coefficient = 0;
    assert!(relation.validate(&ctx).is_err());
    let bad = MultiplicationCircuit {
        input_count: 1,
        gates: vec![MultiplyGate { left: 1, right: 0 }],
    };
    assert!(bad.compile(&ctx).is_err());
    assert!(bad.witness(&ctx, &[ctx.one()]).is_err());
    assert!(MultiplicationCircuit::repeated_squaring(0).is_err());
    let valid = MultiplicationCircuit::repeated_squaring(1).unwrap();
    assert!(valid.witness(&ctx, &[]).is_err());
    let mixed = [MultiPoly::zero(2), MultiPoly::zero(3), MultiPoly::zero(2)];
    assert!(explicit_relation().evaluate_affine(&ctx, &mixed).is_err());
}

#[test]
fn descriptor_binds_matrices_shape_and_ring() {
    let ctx = RingContext::new(97, 4).unwrap();
    let relation = explicit_relation();
    let original = relation.descriptor(&ctx).unwrap();
    let mut changed = relation.clone();
    changed.rows[0].a[0].coefficient += 1;
    assert_ne!(original, changed.descriptor(&ctx).unwrap());
    changed = relation.clone();
    changed.width += 1;
    assert_ne!(original, changed.descriptor(&ctx).unwrap());
    let other_ring = RingContext::new(101, 4).unwrap();
    assert_ne!(original, relation.descriptor(&other_ring).unwrap());
}

#[test]
fn multiple_inputs_compile_to_explicit_wires_without_constant_convention() {
    let ctx = RingContext::new(97, 4).unwrap();
    let circuit = MultiplicationCircuit {
        input_count: 2,
        gates: vec![
            MultiplyGate { left: 0, right: 1 },
            MultiplyGate { left: 2, right: 0 },
        ],
    };
    let relation = circuit.compile(&ctx).unwrap();
    let witness = circuit
        .witness(&ctx, &[ctx.constant(2), ctx.constant(3)])
        .unwrap();
    assert_eq!(
        witness.iter().map(|v| v[0]).collect::<Vec<_>>(),
        vec![2, 3, 6, 12]
    );
    assert_eq!(
        relation
            .evaluate(&ctx, &embed_witness(&ctx, &witness).unwrap())
            .unwrap(),
        vec![ctx.zero(); 2]
    );
}
