use super::*;
use crate::{
    layout::{growth, horizon_bound, pack_digits},
    sumcheck::Tables,
};
use std::time::{Duration, Instant};

fn check_witness(ctx: &RingContext, w: &Witness, width: usize, bound: i128) -> Result<()> {
    if w.len() != width || w.iter().any(|p| p.len() != ctx.n) {
        return Err(Error::Dimension("range witness dimensions".into()));
    }
    if witness_norm(w)? > bound {
        return Err(Error::BoundExceeded("range witness".into()));
    }
    Ok(())
}

/// Check a supplied opening of the side accumulator against Definition 12.
/// Use bound zero for initialization, or depth times `params.delta()?` for
/// the honest depth-dependent bound in Corollary 2.
pub fn validate_side_opening(
    params: &ProtocolParams,
    key: &CommitmentKey,
    side: &RangeAccumulator,
    w: &Witness,
    bound: i128,
) -> Result<()> {
    check_side(params, key, side, w, bound, &Layout::new(params)?)
}

/// Definition 12 with the input-only extension width.
pub fn validate_fold_input_opening(
    params: &ProtocolParams,
    key: &CommitmentKey,
    side: &RangeAccumulator,
    w: &Witness,
    bound: i128,
) -> Result<()> {
    check_side(
        params,
        key,
        side,
        w,
        bound,
        &Layout::for_fold_inputs(params)?,
    )
}

fn check_side(
    params: &ProtocolParams,
    key: &CommitmentKey,
    side: &RangeAccumulator,
    w: &Witness,
    bound: i128,
    layout: &Layout,
) -> Result<()> {
    let ctx = &params.ring;
    if key.rank() != params.commitment_rank || key.width() != layout.extended_width {
        return Err(Error::Dimension("side commitment key".into()));
    }
    check_witness(ctx, w, layout.extended_width, bound)?;
    if key.commit(ctx, w)? != side.commitment {
        return Err(err("side opening mismatch"));
    }
    if mle_ring(ctx, &embed_witness(ctx, w)?, &side.point)? != side.value {
        return Err(err("side evaluation mismatch"));
    }
    Ok(())
}

fn check_inputs(
    params: &ProtocolParams,
    key: &CommitmentKey,
    inputs: &BatchInputs<'_>,
    w: &BatchWitnesses<'_>,
) -> Result<()> {
    if w.fresh.len() != params.fold_arity {
        return Err(Error::Dimension("fresh witness count".into()));
    }
    let ctx = &params.ring;
    let check = |w: &Witness, c: &Commitment, bound| {
        check_witness(ctx, w, params.witness_width, bound)?;
        if key.commit_padded(ctx, w)? != *c {
            return Err(err("main or fresh opening mismatch"));
        }
        Ok(())
    };
    check(w.incoming, &inputs.incoming.commitment, params.main_bound)?;
    match (w.folded, inputs.folded) {
        (Some(w), Some(state)) => check(w, &state.commitment, params.folded_bound)?,
        (None, None) => (),
        _ => return Err(err("range witness scope differs from statement")),
    }
    for (w, c) in w.fresh.iter().zip(inputs.fresh) {
        check(w, c, 1)?;
    }
    Ok(())
}

// Every short table is supported only in block 0. Its MLE contains the
// factor eq(r_limb, 0), even at a non-Boolean evaluation point.
fn cross_evaluations(
    ctx: &RingContext,
    layout: &Layout,
    w: &BatchWitnesses<'_>,
    point: &[u128],
) -> Result<(Option<Ring>, Vec<Ring>)> {
    let (limb, suffix) = point.split_at(layout.h);
    let factor = limb.iter().fold(1, |a, &r| ctx.fmul(a, ctx.fsub(1, r)));
    let eval = |v: &Witness| ctx.scale(&mle_ring(ctx, &embed_witness(ctx, v)?, suffix)?, factor);
    let inputs = std::iter::once(w.incoming)
        .chain(w.fresh)
        .map(eval)
        .collect::<Result<_>>()?;
    Ok((w.folded.map(eval).transpose()?, inputs))
}

fn update_witness(
    params: &ProtocolParams,
    w: &BatchWitnesses<'_>,
    digits: &Witness,
    chi: &[SmallChallenge],
) -> Result<Witness> {
    let mut next = w.side.clone();
    let vectors = std::iter::once(digits)
        .chain(w.folded)
        .chain(std::iter::once(w.incoming))
        .chain(w.fresh);
    for (c, v) in chi.iter().zip(vectors) {
        // The omitted entries of the main and fresh vectors are exactly zero.
        for (sum, p) in next.iter_mut().zip(v) {
            for (s, x) in sum.iter_mut().zip(integer_mul(&params.ring, c, p)?) {
                *s = s.checked_add(x).ok_or(Error::ArithmeticOverflow)?;
            }
        }
    }
    let bound = witness_norm(w.side)?
        .checked_add(growth(params, w.folded.is_some())?)
        .ok_or(Error::ArithmeticOverflow)?;
    if witness_norm(&next)? > bound.min(horizon_bound(params, w.folded.is_some())?) {
        return Err(Error::BoundExceeded("side witness growth".into()));
    }
    Ok(next)
}

/// Prove the ranges of the input accumulator, any included folded state and the fresh inputs.
/// Returns the messages, the updated public side claim and its integer opening.
pub fn prove<'a, 'b>(
    params: &ProtocolParams,
    extended_key: &CommitmentKey,
    inputs: impl Into<BatchInputs<'a>>,
    side: &RangeAccumulator,
    witnesses: impl Into<BatchWitnesses<'b>>,
    transcript: &mut impl Transcript,
) -> Result<(RangeProof, RangeAccumulator, Witness)> {
    let (proof, next, opening, _) =
        prove_profiled(params, extended_key, inputs, side, witnesses, transcript)?;
    Ok((proof, next, opening))
}

/// Wall-clock phase times, using the same scope as Figure 2's profiler.
/// The total ends before dropping remaining scratch buffers.
#[derive(Clone, Copy, Debug)]
pub struct ProverTimings {
    pub input_validation: Duration,
    /// Packing, digit commitment, old evaluations and public transcript binding.
    pub first_message: Duration,
    /// Batching challenges, table construction and all sumcheck rounds.
    pub sumcheck: Duration,
    /// Terminal message, additive update and line reduction.
    pub side_update: Duration,
    pub total: Duration,
}

/// Perform the same checks and proof computations as [prove], with phase times.
pub fn prove_profiled<'a, 'b>(
    params: &ProtocolParams,
    extended_key: &CommitmentKey,
    inputs: impl Into<BatchInputs<'a>>,
    side: &RangeAccumulator,
    witnesses: impl Into<BatchWitnesses<'b>>,
    transcript: &mut impl Transcript,
) -> Result<(RangeProof, RangeAccumulator, Witness, ProverTimings)> {
    let start = Instant::now();
    let inputs = inputs.into();
    let witnesses = witnesses.into();
    let layout = Layout::derive(params, inputs.folded.is_some())?;
    let ctx = &params.ring;
    validate_public(params, extended_key, &inputs, side, &layout)?;
    check_inputs(params, extended_key, &inputs, &witnesses)?;
    check_side(
        params,
        extended_key,
        side,
        witnesses.side,
        horizon_bound(params, layout.includes_folded())?,
        &layout,
    )?;

    let validated = Instant::now();
    let digits = pack_digits(ctx, &layout, witnesses.incoming, witnesses.folded)?;
    let (folded_at_old, inputs_at_old) = cross_evaluations(ctx, &layout, &witnesses, &side.point)?;
    let first = FirstMessage {
        digit_commitment: extended_key.commit(ctx, &digits)?,
        digit_at_old: mle_ring(ctx, &embed_witness(ctx, &digits)?, &side.point)?,
        folded_at_old,
        inputs_at_old,
    };
    absorb_context(params, extended_key, &inputs, side, &layout, transcript)?;
    transcript.absorb("rp/first", &first_bytes(&first))?;
    let first_sent = Instant::now();
    let mut sc = Sumcheck::start(ctx, &layout, transcript)?;
    let mut rounds = Vec::with_capacity(layout.mu);
    {
        let mut tables = Tables::new(ctx, &layout, &sc, &digits, &witnesses);
        for _ in 0..layout.mu {
            let round = tables.round(ctx);
            let r = sc.accept(ctx, &round, transcript)?;
            tables.bind(ctx, r);
            rounds.push(round);
        }
    }

    let rounds_done = Instant::now();
    let r1 = &sc.point[..layout.ell_hat];
    let (folded_at_new, inputs_at_new) = cross_evaluations(ctx, &layout, &witnesses, r1)?;
    let terminal = TerminalMessage {
        side_at_new: mle_ring(ctx, &embed_witness(ctx, witnesses.side)?, r1)?,
        digit_at_new: mle_ring(ctx, &embed_witness(ctx, &digits)?, r1)?,
        folded_at_new,
        inputs_at_new,
    };
    sc.check_terminal(params, &layout, &terminal)?;
    transcript.absorb("rp/terminal", &terminal_bytes(&terminal))?;
    let chi = challenges(params, &layout, transcript)?;
    let claims = folded_claims(ctx, &inputs, side, &first, &terminal, &chi)?;
    let next = update_witness(params, &witnesses, &digits, &chi)?;
    let line = LineMessage {
        coefficients: line_polynomial(ctx, &embed_witness(ctx, &next)?, &side.point, r1)?,
    };
    let state = finish(ctx, claims, &side.point, r1, &line, transcript)?;
    let done = Instant::now();
    let timings = ProverTimings {
        input_validation: validated - start,
        first_message: first_sent - validated,
        sumcheck: rounds_done - first_sent,
        side_update: done - rounds_done,
        total: done - start,
    };
    Ok((
        RangeProof {
            first,
            rounds,
            terminal,
            line,
        },
        state,
        next,
        timings,
    ))
}
