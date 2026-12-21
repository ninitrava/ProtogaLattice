use crate::common::*;
use crate::{affine_witness, divide_ideal, validate_quotients, FoldProof};
use pgl_core::*;
use std::time::{Duration, Instant};

/// Measured wall-clock phases for one call. Input validation includes checking
/// all supplied openings; folding starts with transcript context binding.
/// The final snapshot precedes destruction of local scratch allocations.
#[derive(Clone, Copy, Debug)]
pub struct ProverTimings {
    pub input_validation: Duration,
    pub folding: Duration,
    pub total: Duration,
}

// Match the shared backbone API, which separates the public and private inputs.
#[allow(clippy::too_many_arguments)]
pub fn prove(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    w_in: &Witness,
    fresh_commitments: &[Commitment],
    fresh_witnesses: &[Witness],
    transcript: &mut impl Transcript,
) -> Result<(FoldProof, MainAccumulator, Witness)> {
    let (proof, accumulator, witness, _) = prove_profiled(
        params,
        key,
        relation,
        incoming,
        w_in,
        fresh_commitments,
        fresh_witnesses,
        transcript,
    )?;
    Ok((proof, accumulator, witness))
}

/// Same computations and validation as `prove`, with separate timing scopes.
#[allow(clippy::too_many_arguments)]
pub fn prove_profiled(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    w_in: &Witness,
    fresh_commitments: &[Commitment],
    fresh_witnesses: &[Witness],
    transcript: &mut impl Transcript,
) -> Result<(FoldProof, MainAccumulator, Witness, ProverTimings)> {
    let start = Instant::now();
    validate_public(params, key, relation, incoming)?;
    check_fresh(params, fresh_commitments)?;
    validate_main_witness(params, key, relation, incoming, w_in, params.main_bound)?;
    if fresh_witnesses.len() != params.fold_arity {
        return Err(Error::Dimension("fresh witness count".into()));
    }
    let ctx = &params.ring;
    for (commitment, witness) in fresh_commitments.iter().zip(fresh_witnesses) {
        if witness.len() != params.witness_width {
            return Err(Error::Dimension("fresh witness width".into()));
        }
        if witness_norm(witness)? > params.fresh_bound {
            return Err(Error::BoundExceeded("fresh witness norm".into()));
        }
        if key.commit(ctx, witness)? != *commitment {
            return Err(invalid("fresh witness commitment"));
        }
        let rows = relation.evaluate(ctx, &embed_witness(ctx, witness)?)?;
        if rows.len() != relation.row_count() || rows.iter().any(|v| !is_zero(ctx, v)) {
            return Err(invalid("fresh witness violates the relation"));
        }
    }
    let input_validation = start.elapsed();
    let fold_start = Instant::now();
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
    let f = rerandomization_coefficients(
        ctx,
        &incoming.beta,
        &deltas,
        &relation.evaluate(ctx, &embed_witness(ctx, w_in)?)?,
    )?;
    if f[0] != incoming.error {
        return Err(invalid("rerandomization constant term"));
    }
    let f_coefficients = f[1..].to_vec();
    transcript.absorb("fold/F", &encode_rings(&f_coefficients))?;
    let alpha = rerandomization_challenge(params, "fold/alpha", transcript)?;
    let beta = update_beta(ctx, &incoming.beta, &deltas, &alpha)?;
    let f_alpha = evaluate_univariate(ctx, &f, &alpha)?;
    let mut witnesses = vec![w_in.clone()];
    witnesses.extend_from_slice(fresh_witnesses);
    let affine = affine_witness(
        ctx,
        &symbolic_coefficients(ctx, params.fold_arity)?,
        &witnesses,
    )?;
    let rows = relation.evaluate_affine(ctx, &affine)?;
    if rows.len() != relation.row_count() {
        return Err(Error::Dimension("affine relation row count".into()));
    }
    let h = weighted_polynomial(ctx, &beta, &rows)?;
    let difference = h.sub(
        ctx,
        &MultiPoly::variable(ctx, params.fold_arity, 0)?.scale(ctx, &f_alpha)?,
    )?;
    let quotients = divide_ideal(ctx, &difference)?;
    validate_quotients(ctx, &quotients, params.fold_arity, params.relation_degree)?;
    transcript.absorb("fold/K", &encode_polynomials(&quotients))?;
    let y = (0..params.fold_arity)
        .map(|_| small(params, "fold/y", transcript))
        .collect::<Result<Vec<_>>>()?;
    let (accumulator, coefficients) = output(
        params,
        incoming,
        fresh_commitments,
        beta,
        &f_alpha,
        &quotients,
        &y,
    )?;
    let witness = combine_witnesses(ctx, &coefficients, &witnesses)?;
    if witness_norm(&witness)? > params.folded_bound {
        return Err(Error::BoundExceeded("folded witness norm".into()));
    }
    let folding = fold_start.elapsed();
    let timings = ProverTimings {
        input_validation,
        folding,
        total: start.elapsed(),
    };
    Ok((
        FoldProof {
            f_coefficients,
            quotients,
        },
        accumulator,
        witness,
        timings,
    ))
}
