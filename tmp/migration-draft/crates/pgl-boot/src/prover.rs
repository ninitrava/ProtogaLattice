use crate::common::*;
use crate::BootProof;
use pgl_core::*;
use pgl_fold::{
    absorb_public, affine_witness, divide_ideal, validate_main_witness, validate_public,
};

pub fn prove(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    w_in: &Witness,
    transcript: &mut impl Transcript,
) -> Result<(BootProof, MainAccumulator, Witness)> {
    validate_public(params, key, relation, incoming)?;
    validate_main_witness(params, key, relation, incoming, w_in, params.folded_bound)?;
    let ctx = &params.ring;
    absorb_public(
        params,
        key,
        relation,
        incoming,
        &[],
        "boot/context",
        transcript,
    )?;
    let digits = decompose(ctx, w_in, params.base, params.boot_arity)?;
    let digit_commitments = digits
        .iter()
        .map(|digit| key.commit(ctx, digit))
        .collect::<Result<Vec<_>>>()?;
    let digit_evaluations = digits
        .iter()
        .map(|digit| {
            let rows = relation.evaluate(ctx, &embed_witness(ctx, digit)?)?;
            if rows.len() != relation.row_count() {
                return Err(Error::Dimension("bootstrap relation row count".into()));
            }
            weighted_evaluation(ctx, &incoming.beta, &rows)
        })
        .collect::<Result<Vec<_>>>()?;
    let coefficients = symbolic_coefficients(ctx, params.boot_arity)?;
    let affine = affine_witness(ctx, &coefficients, &digits)?;
    let rows = relation.evaluate_affine(ctx, &affine)?;
    if rows.len() != relation.row_count() {
        return Err(Error::Dimension("bootstrap affine row count".into()));
    }
    let h = weighted_polynomial(ctx, &incoming.beta, &rows)?;
    let mut interpolation = MultiPoly::zero(params.boot_arity);
    for (coefficient, evaluation) in coefficients.iter().zip(&digit_evaluations) {
        interpolation = interpolation.add(ctx, &coefficient.scale(ctx, evaluation)?)?;
    }
    let quotients = divide_ideal(ctx, &h.sub(ctx, &interpolation)?)?;
    let proof = BootProof {
        digit_commitments,
        digit_evaluations,
        quotients,
    };
    validate_message(params, incoming, &proof)?;
    absorb_message(&proof, transcript)?;
    let y = sample(params, transcript)?;
    let (accumulator, coefficients) = output(params, incoming, &proof, &y)?;
    let witness = combine_witnesses(ctx, &coefficients, &digits)?;
    if witness_norm(&witness)? > params.main_bound {
        return Err(Error::BoundExceeded("bootstrap output witness norm".into()));
    }
    Ok((proof, accumulator, witness))
}
