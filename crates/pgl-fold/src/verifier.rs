use crate::common::*;
use crate::{validate_quotients, FoldProof};
use pgl_core::*;

pub fn verify(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    fresh_commitments: &[Commitment],
    proof: &FoldProof,
    transcript: &mut impl Transcript,
) -> Result<MainAccumulator> {
    validate_public(params, key, relation, incoming)?;
    check_fresh(params, fresh_commitments)?;
    let ctx = &params.ring;
    absorb_public(
        params,
        key,
        relation,
        incoming,
        fresh_commitments,
        "fold/context",
        transcript,
    )?;
    let delta = rerandomization_challenge(params, "fold/delta", transcript)?;
    let deltas = delta_vector(ctx, &delta, incoming.beta.len())?;
    if proof.f_coefficients.len() != incoming.beta.len() {
        return Err(Error::Dimension("rerandomization coefficient count".into()));
    }
    for value in &proof.f_coefficients {
        ctx.validate(value)?;
    }
    transcript.absorb("fold/F", &encode_rings(&proof.f_coefficients))?;
    let alpha = rerandomization_challenge(params, "fold/alpha", transcript)?;
    let beta = update_beta(ctx, &incoming.beta, &deltas, &alpha)?;
    let mut f = vec![incoming.error.clone()];
    f.extend_from_slice(&proof.f_coefficients);
    let f_alpha = evaluate_univariate(ctx, &f, &alpha)?;
    validate_quotients(
        ctx,
        &proof.quotients,
        params.fold_arity,
        params.relation_degree,
    )?;
    transcript.absorb("fold/K", &encode_polynomials(&proof.quotients))?;
    let y = (0..params.fold_arity)
        .map(|_| small(params, "fold/y", transcript))
        .collect::<Result<Vec<_>>>()?;
    Ok(output(
        params,
        incoming,
        fresh_commitments,
        beta,
        &f_alpha,
        &proof.quotients,
        &y,
    )?
    .0)
}
