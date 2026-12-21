//! ProtogaLattice v4, Appendix C.2, Figure 5 over the base field.
//!
//! [prove] and [verify] output a pending [RangeAccumulator]. The caller must
//! retain the same extension key across updates. When using Figure 2, check
//! [CommitmentKey::ensure_prefix] against its key before the interaction.
//! [validate_side_opening] checks Definition 12 given the actual witness.
//! This reference uses an interactive challenge source, without Fiat–Shamir.
mod layout;
mod messages;
mod prover;
mod sumcheck;
mod transcript;

pub use layout::{decompose_ternary, fold_input_delta, ternary_gadget, Layout};
pub use messages::*;
pub use prover::{
    prove, prove_profiled, validate_fold_input_opening, validate_side_opening, ProverTimings,
};
pub use transcript::RangeTranscript;

use pgl_core::*;
use sumcheck::Sumcheck;
use transcript::{absorb_context, scalar};

fn err(message: &str) -> Error {
    Error::InvalidProof(message.into())
}

/// Trivial public side accumulator in Definition 12, at the all-zero point.
/// Its opening consists of `Layout::extended_width` zero ring elements.
pub fn initial_side(params: &ProtocolParams) -> Result<RangeAccumulator> {
    zero_side(params, Layout::new(params)?)
}

/// Start a standalone Fold range proof with its smaller side accumulator.
pub fn initial_fold_input_side(params: &ProtocolParams) -> Result<RangeAccumulator> {
    zero_side(params, Layout::for_fold_inputs(params)?)
}

fn zero_side(params: &ProtocolParams, layout: Layout) -> Result<RangeAccumulator> {
    Ok(RangeAccumulator {
        commitment: Commitment(vec![params.ring.zero(); params.commitment_rank]),
        point: vec![0; layout.ell_hat],
        value: params.ring.zero(),
    })
}

fn validate_commitment(ctx: &RingContext, c: &Commitment, rank: usize) -> Result<()> {
    if c.0.len() != rank {
        return Err(err("commitment rank mismatch"));
    }
    for r in &c.0 {
        ctx.validate(r)?;
    }
    Ok(())
}
fn validate_public(
    params: &ProtocolParams,
    key: &CommitmentKey,
    inputs: &BatchInputs<'_>,
    side: &RangeAccumulator,
    layout: &Layout,
) -> Result<()> {
    key.validate(&params.ring)?;
    if key.width() != layout.extended_width || key.rank() != params.commitment_rank {
        return Err(err("extended commitment key dimensions"));
    }
    if inputs.fresh.len() != params.fold_arity {
        return Err(err("fresh commitment count"));
    }
    for c in std::iter::once(&inputs.incoming.commitment)
        .chain(inputs.folded.map(|s| &s.commitment))
        .chain(inputs.fresh.iter())
        .chain(std::iter::once(&side.commitment))
    {
        validate_commitment(&params.ring, c, params.commitment_rank)?;
    }
    for main in std::iter::once(inputs.incoming).chain(inputs.folded) {
        params.ring.validate(&main.error)?;
        for b in &main.beta {
            params.ring.validate(b)?;
        }
    }
    if side.point.len() != layout.ell_hat {
        return Err(err("side evaluation point dimension"));
    }
    if side.point.iter().any(|&r| r >= params.ring.q) {
        return Err(err("noncanonical side point"));
    }
    params.ring.validate(&side.value)?;
    Ok(())
}

fn first_bytes(m: &FirstMessage) -> Vec<u8> {
    let mut b = encode_commitments(std::slice::from_ref(&m.digit_commitment));
    let mut values = vec![m.digit_at_old.clone()];
    values.extend(m.folded_at_old.iter().cloned());
    b.extend(encode_rings(&values));
    b.extend_from_slice(&encode_rings(&m.inputs_at_old));
    b
}
fn terminal_bytes(m: &TerminalMessage) -> Vec<u8> {
    let mut values = vec![m.side_at_new.clone(), m.digit_at_new.clone()];
    values.extend(m.folded_at_new.iter().cloned());
    let mut b = encode_rings(&values);
    b.extend_from_slice(&encode_rings(&m.inputs_at_new));
    b
}
fn validate_first(params: &ProtocolParams, layout: &Layout, first: &FirstMessage) -> Result<()> {
    validate_commitment(
        &params.ring,
        &first.digit_commitment,
        params.commitment_rank,
    )?;
    if first.inputs_at_old.len() != params.fold_arity + 1
        || first.folded_at_old.is_some() != layout.includes_folded()
    {
        return Err(err("first evaluation count"));
    }
    for r in std::iter::once(&first.digit_at_old)
        .chain(&first.folded_at_old)
        .chain(first.inputs_at_old.iter())
    {
        params.ring.validate(r)?;
    }
    Ok(())
}

/// Sample chi_d, optional chi', chi_0, ..., chi_k after the cross-evaluations.
fn challenges(
    params: &ProtocolParams,
    layout: &Layout,
    transcript: &mut impl Transcript,
) -> Result<Vec<SmallChallenge>> {
    (0..layout.challenge_count(params.fold_arity))
        .map(|_| {
            let c = transcript.challenge_small("rp/chi")?;
            validate_small(&params.ring, &c, params.challenge_l1_bound)?;
            if c.iter()
                .any(|x| x.unsigned_abs() > params.challenge_coefficient_bound as u128)
            {
                return Err(Error::BoundExceeded("range challenge coefficient".into()));
            }
            Ok(c)
        })
        .collect()
}

struct Claims {
    commitment: Commitment,
    old: Ring,
    new: Ring,
}

fn folded_claims(
    ctx: &RingContext,
    inputs: &BatchInputs<'_>,
    side: &RangeAccumulator,
    first: &FirstMessage,
    terminal: &TerminalMessage,
    chi: &[SmallChallenge],
) -> Result<Claims> {
    let commitments = std::iter::once(&first.digit_commitment)
        .chain(inputs.folded.map(|s| &s.commitment))
        .chain(std::iter::once(&inputs.incoming.commitment))
        .chain(inputs.fresh);
    let at_old = std::iter::once(&first.digit_at_old)
        .chain(&first.folded_at_old)
        .chain(&first.inputs_at_old);
    let at_new = std::iter::once(&terminal.digit_at_new)
        .chain(&terminal.folded_at_new)
        .chain(&terminal.inputs_at_new);
    let mut commitment = side.commitment.clone();
    let mut old = side.value.clone();
    let mut new = terminal.side_at_new.clone();
    for (((c, t), u), v) in chi.iter().zip(commitments).zip(at_old).zip(at_new) {
        let c = ctx.from_integer(c)?;
        for (sum, entry) in commitment.0.iter_mut().zip(&t.0) {
            *sum = ctx.add(sum, &ctx.mul(&c, entry)?)?;
        }
        old = ctx.add(&old, &ctx.mul(&c, u)?)?;
        new = ctx.add(&new, &ctx.mul(&c, v)?)?;
    }
    Ok(Claims {
        commitment,
        old,
        new,
    })
}

fn finish(
    ctx: &RingContext,
    claims: Claims,
    old: &[u128],
    new: &[u128],
    line: &LineMessage,
    transcript: &mut impl Transcript,
) -> Result<RangeAccumulator> {
    let coefficients = &line.coefficients;
    if coefficients.is_empty() || coefficients.len() > old.len() + 1 {
        return Err(err("line polynomial degree"));
    }
    let at_one = coefficients
        .iter()
        .try_fold(ctx.zero(), |s, a| ctx.add(&s, a))?;
    if coefficients[0] != claims.old || at_one != claims.new {
        return Err(err("line polynomial endpoints"));
    }
    transcript.absorb("rp/line", &encode_rings(coefficients))?;
    let alpha = scalar(ctx, transcript, "rp/line-challenge")?;
    let point = old
        .iter()
        .zip(new)
        .map(|(&a, &b)| ctx.fadd(a, ctx.fmul(alpha, ctx.fsub(b, a))))
        .collect();
    let value = coefficients
        .iter()
        .rev()
        .try_fold(ctx.zero(), |s, a| ctx.add(&ctx.scale(&s, alpha)?, a))?;
    Ok(RangeAccumulator {
        commitment: claims.commitment,
        point,
        value,
    })
}

/// Check the public Figure 5 messages and derive the next pending side claim.
/// The application supplies the verifier's challenges for this interaction.
pub fn verify<'a>(
    params: &ProtocolParams,
    extended_key: &CommitmentKey,
    inputs: impl Into<BatchInputs<'a>>,
    side: &RangeAccumulator,
    proof: &RangeProof,
    transcript: &mut impl Transcript,
) -> Result<RangeAccumulator> {
    let inputs = inputs.into();
    let layout = Layout::derive(params, inputs.folded.is_some())?;
    let ctx = &params.ring;
    validate_public(params, extended_key, &inputs, side, &layout)?;
    validate_first(params, &layout, &proof.first)?;
    if proof.rounds.len() != layout.mu {
        return Err(err("sumcheck round count"));
    }
    absorb_context(params, extended_key, &inputs, side, &layout, transcript)?;
    transcript.absorb("rp/first", &first_bytes(&proof.first))?;
    let mut sc = Sumcheck::start(ctx, &layout, transcript)?;
    for round in &proof.rounds {
        sc.accept(ctx, round, transcript)?;
    }
    sc.check_terminal(params, &layout, &proof.terminal)?;
    transcript.absorb("rp/terminal", &terminal_bytes(&proof.terminal))?;
    let chi = challenges(params, &layout, transcript)?;
    let claims = folded_claims(ctx, &inputs, side, &proof.first, &proof.terminal, &chi)?;
    finish(
        ctx,
        claims,
        &side.point,
        &sc.point[..layout.ell_hat],
        &proof.line,
        transcript,
    )
}

#[cfg(test)]
mod tests;
