//! Generated circuit fixtures. Benchmarks use OS-random keys; tests use fixed data.
#![allow(dead_code)]
use pgl_core::{
    crt_field::CrtField,
    sampling::{uniform_scalar, RandomSource},
};
use pgl_core::{paper_params::*, r1cs::*, *};

pub struct Fixture {
    pub params: ProtocolParams,
    pub key: CommitmentKey,
    pub relation: R1csRelation,
    pub incoming: MainAccumulator,
    pub witness: Witness,
    pub fresh_commitments: Vec<Commitment>,
    pub fresh_witnesses: Vec<Witness>,
}

pub fn fixture(profile: PaperProfile, width: usize) -> Result<Fixture> {
    let mut seed = 0x84b7_2c15_b19e_6d30_932a_8fc1u128;
    fixture_with_source(profile, width, |q| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        Ok(seed % q)
    })
}

pub fn random_fixture(
    profile: PaperProfile,
    width: usize,
    rng: &mut impl RandomSource,
) -> Result<Fixture> {
    fixture_with_source(profile, width, |q| uniform_scalar(rng, q))
}

fn fixture_with_source(
    profile: PaperProfile,
    width: usize,
    mut sample: impl FnMut(u128) -> Result<u128>,
) -> Result<Fixture> {
    if profile.relation_degree != 2 || width < 2 {
        return Err(Error::InvalidParameter(
            "R1CS fixture needs degree2 and width>=2".into(),
        ));
    }
    let mut params = profile.protocol_params()?;
    params.witness_width = width;
    params.validate_fold()?;
    let ctx = &params.ring;
    let circuit = MultiplicationCircuit {
        input_count: 1,
        gates: (0..width - 1)
            .map(|i| MultiplyGate { left: i, right: 0 })
            .collect(),
    };
    let relation = circuit.compile(ctx)?;
    let mut rows = Vec::with_capacity(params.commitment_rank);
    for _ in 0..params.commitment_rank {
        let mut row = Vec::with_capacity(width);
        for _ in 0..width {
            let mut coefficients = Vec::with_capacity(ctx.n);
            for _ in 0..ctx.n {
                coefficients.push(sample(ctx.q)?);
            }
            row.push(Ring(coefficients));
        }
        rows.push(row);
    }
    let key = CommitmentKey { rows };
    // Nontrivial relaxed accumulator: dense bounded coefficients, not a fresh
    // solution. Its public error is computed from its actual relation values.
    let witness: Witness = (0..width)
        .map(|j| {
            (0..ctx.n)
                .map(|i| ((j * 17 + i * 7 + 3) % 19) as i128 - 9)
                .collect()
        })
        .collect();
    let t = (usize::BITS - (relation.row_count() - 1).leading_zeros()) as usize;
    let beta: Vec<_> = (0..t)
        .map(|j| {
            let coefficients = (0..ctx.n)
                .map(|i| (i * 13 + j * 7 + 1) as i128)
                .collect::<Vec<_>>();
            ctx.from_integer(&coefficients)
        })
        .collect::<Result<_>>()?;
    let incoming = MainAccumulator {
        commitment: key.commit(ctx, &witness)?,
        error: weighted_evaluation(
            ctx,
            &beta,
            &relation.evaluate(ctx, &embed_witness(ctx, &witness)?)?,
        )?,
        beta,
    };
    let mut fresh_witnesses = Vec::new();
    for j in 0..params.fold_arity {
        let mut input = ctx.zero();
        input.0[(2 * j + 1) % ctx.n] = 1;
        fresh_witnesses.push(circuit.witness(ctx, &[input])?);
    }
    let fresh_commitments = fresh_witnesses
        .iter()
        .map(|w| key.commit(ctx, w))
        .collect::<Result<_>>()?;
    Ok(Fixture {
        params,
        key,
        relation,
        incoming,
        witness,
        fresh_commitments,
        fresh_witnesses,
    })
}

/// Fixed algebraic regression tape. Delta/alpha lie in the designated field;
/// y_j lie in the exact ball. This tape is not a uniform sampler.
pub fn test_tape(k: usize) -> ScriptedTranscript {
    let q = if k == 3 { Q74 } else { Q70 };
    let ctx = RingContext::new(q, 64).unwrap();
    let field = CrtField::new(&ctx).unwrap();
    let mut challenges = vec![
        Challenge::Ring(field.embed(&[q - 1, 2, 3, 7]).unwrap()),
        Challenge::Ring(field.embed(&[5, q - 2, 11, 13]).unwrap()),
    ];
    challenges.extend((0..k).map(|j| {
        let mut c = vec![0i128; 64];
        for i in 0..16 {
            c[(i * 3 + j * 7) % 64] = if (i + j) % 3 == 0 { -3 } else { 3 };
        }
        Challenge::Small(c)
    }));
    ScriptedTranscript::new(challenges)
}

pub fn check_output(f: &Fixture, output: &MainAccumulator, witness: &Witness) -> Result<()> {
    let ctx = &f.params.ring;
    if f.key.commit(ctx, witness)? != output.commitment {
        return Err(Error::InvalidProof(
            "output commitment does not open".into(),
        ));
    }
    let values = f.relation.evaluate(ctx, &embed_witness(ctx, witness)?)?;
    if weighted_evaluation(ctx, &output.beta, &values)? != output.error {
        return Err(Error::InvalidProof("output weighted relation fails".into()));
    }
    if witness_norm(witness)? > f.params.folded_bound {
        return Err(Error::BoundExceeded("output witness".into()));
    }
    Ok(())
}
