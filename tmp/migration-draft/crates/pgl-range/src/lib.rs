//! Base-field reference for Figure 5 of ProtogaLattice v4.
//!
//! Verification enforces all immediate range-proof checks and returns a deferred
//! side accumulator. It is not a decider or a final argument. Challenges come
//! from the caller's interactive `Transcript`; no Fiat--Shamir hash is supplied.
//! The deliberately bounded brute-force sumcheck is for small reference cases.
mod field;
mod gadget;
mod layout;
mod messages;
pub use gadget::{decompose_ternary, ternary_gadget};
pub use layout::Layout;
pub use messages::*;
use pgl_core::*;
pub use pgl_core::{Error, Result};

const MAX_COEFFICIENTS: usize = 1024;
fn err(message: &str) -> Error {
    Error::InvalidProof(message.into())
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
    inputs: &RangeInputs,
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
        .chain(std::iter::once(&inputs.folded.commitment))
        .chain(inputs.fresh.iter())
        .chain(std::iter::once(&side.commitment))
    {
        validate_commitment(&params.ring, c, params.commitment_rank)?;
    }
    for main in [&inputs.incoming, &inputs.folded] {
        params.ring.validate(&main.error)?;
        for b in &main.beta {
            params.ring.validate(b)?;
        }
    }
    if side.point.len() != layout.ell_hat {
        return Err(err("side evaluation point dimension"));
    }
    field::canonical(&side.point, params.ring.q)?;
    params.ring.validate(&side.value)?;
    Ok(())
}

fn absorb_context(
    params: &ProtocolParams,
    key: &CommitmentKey,
    inputs: &RangeInputs,
    side: &RangeAccumulator,
    transcript: &mut impl Transcript,
) -> Result<()> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"PGL-v4/base-field-range/reference-v1");
    bytes.extend_from_slice(&encode_scalars(&[
        params.ring.q,
        params.ring.n as u128,
        params.witness_width as u128,
        params.commitment_rank as u128,
        params.fold_arity as u128,
        params.boot_arity as u128,
        params.relation_degree as u128,
        params.max_cycles as u128,
    ]));
    for v in [
        params.fresh_bound,
        params.main_bound,
        params.folded_bound,
        params.base,
        params.challenge_l1_bound,
    ] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes.extend_from_slice(&encode_commitments(
        &key.rows.iter().cloned().map(Commitment).collect::<Vec<_>>(),
    ));
    for main in [&inputs.incoming, &inputs.folded] {
        bytes.extend_from_slice(&encode_commitments(std::slice::from_ref(&main.commitment)));
        bytes.extend_from_slice(&encode_rings(&main.beta));
        bytes.extend_from_slice(&encode_rings(std::slice::from_ref(&main.error)));
    }
    bytes.extend_from_slice(&encode_commitments(&inputs.fresh));
    bytes.extend_from_slice(&encode_commitments(std::slice::from_ref(&side.commitment)));
    bytes.extend_from_slice(&encode_scalars(&side.point));
    bytes.extend_from_slice(&encode_rings(std::slice::from_ref(&side.value)));
    transcript.absorb("rp/context", &bytes)
}
fn first_bytes(m: &FirstMessage) -> Vec<u8> {
    let mut b = encode_commitments(std::slice::from_ref(&m.digit_commitment));
    b.extend_from_slice(&encode_rings(&[
        m.digit_at_old.clone(),
        m.folded_at_old.clone(),
    ]));
    b.extend_from_slice(&encode_rings(&m.inputs_at_old));
    b
}
fn terminal_bytes(m: &TerminalMessage) -> Vec<u8> {
    let mut b = encode_rings(&[
        m.side_at_new.clone(),
        m.digit_at_new.clone(),
        m.folded_at_new.clone(),
    ]);
    b.extend_from_slice(&encode_rings(&m.inputs_at_new));
    b
}
fn scalar(ctx: &RingContext, transcript: &mut impl Transcript, label: &'static str) -> Result<u128> {
    let r = transcript.challenge_scalar(label)?;
    field::canonical(&[r], ctx.q)?;
    Ok(r)
}
fn batch(
    ctx: &RingContext,
    layout: &Layout,
    transcript: &mut impl Transcript,
) -> Result<(Vec<u128>, u128)> {
    let tau = (0..layout.mu)
        .map(|_| scalar(ctx, transcript, "rp/tau"))
        .collect::<Result<Vec<_>>>()?;
    Ok((tau, scalar(ctx, transcript, "rp/rho")?))
}
fn chi(
    params: &ProtocolParams,
    transcript: &mut impl Transcript,
) -> Result<(Vec<IntegerPolynomial>, Vec<Ring>)> {
    let mut integers = Vec::new();
    let mut rings = Vec::new();
    // Independent challenge calls for d, folded, incoming, and each fresh input.
    for _ in 0..params.fold_arity + 3 {
        let c = transcript.challenge_small("rp/chi")?;
        validate_small(&params.ring, &c, params.challenge_l1_bound)?;
        rings.push(params.ring.from_integer(&c)?);
        integers.push(c);
    }
    Ok((integers, rings))
}

fn pack_digits(
    ctx: &RingContext,
    layout: &Layout,
    incoming: &Witness,
    folded: &Witness,
) -> Result<Witness> {
    let m = incoming.len();
    let mut packed = vec![vec![0; ctx.n]; layout.extended_width];
    for (w, weights, start) in [
        (incoming, &layout.gadget_incoming, 0),
        (folded, &layout.gadget_folded, layout.gadget_incoming.len()),
    ] {
        for (j, p) in w.iter().enumerate() {
            for (r, value) in p.iter().enumerate() {
                for (i, d) in decompose_ternary(*value, weights)?.into_iter().enumerate() {
                    packed[(start + i) * m + j][r] = d;
                }
            }
        }
    }
    Ok(packed)
}
fn coefficient_table(ctx: &RingContext, w: &Witness) -> Result<Vec<u128>> {
    Ok(embed_witness(ctx, w)?
        .into_iter()
        .flat_map(|x| x.0)
        .collect())
}
fn check_witness(ctx: &RingContext, w: &Witness, width: usize, bound: i128) -> Result<()> {
    if w.len() != width || w.iter().any(|p| p.len() != ctx.n) {
        return Err(err("integer witness dimensions"));
    }
    if witness_norm(w)? > bound {
        return Err(Error::BoundExceeded("range witness".into()));
    }
    Ok(())
}

struct Tables {
    digit: Vec<u128>,
    folded: Vec<u128>,
    inputs: Vec<Vec<u128>>,
}
fn scalar_equation(
    ctx: &RingContext,
    layout: &Layout,
    tau: &[u128],
    rho: u128,
    point: &[u128],
    yd: u128,
    ym: u128,
    ys: &[u128],
) -> Result<u128> {
    let q = ctx.q;
    let k = ys.len() - 1;
    let ternary = |y| field::mul(y, field::sub(field::mul(y, y, q), 1, q), q);
    let mut t = ternary(yd);
    for (j, y) in ys.iter().enumerate().skip(1) {
        t = field::add(
            t,
            field::mul(field::pow(rho, j as u128, q), ternary(*y), q),
            q,
        );
    }
    let (g0, g1) = layout.gadget_tables();
    let a = mle_scalar(ctx, &g0, &point[..layout.h])?;
    let b = mle_scalar(ctx, &g1, &point[..layout.h])?;
    let consistency = field::add(
        field::mul(
            field::pow(rho, (k + 1) as u128, q),
            field::sub(field::mul(a, yd, q), ys[0], q),
            q,
        ),
        field::mul(
            field::pow(rho, (k + 2) as u128, q),
            field::sub(field::mul(b, yd, q), ym, q),
            q,
        ),
        q,
    );
    Ok(field::add(
        field::mul(equality(ctx, tau, point)?, t, q),
        field::mul(
            equality(ctx, &tau[layout.h..], &point[layout.h..])?,
            consistency,
            q,
        ),
        q,
    ))
}
fn polynomial_value(
    ctx: &RingContext,
    layout: &Layout,
    tables: &Tables,
    tau: &[u128],
    rho: u128,
    point: &[u128],
) -> Result<u128> {
    let ys = tables
        .inputs
        .iter()
        .map(|t| mle_scalar(ctx, t, point))
        .collect::<Result<Vec<_>>>()?;
    scalar_equation(
        ctx,
        layout,
        tau,
        rho,
        point,
        mle_scalar(ctx, &tables.digit, point)?,
        mle_scalar(ctx, &tables.folded, point)?,
        &ys,
    )
}
fn round_polynomial(
    ctx: &RingContext,
    layout: &Layout,
    tables: &Tables,
    tau: &[u128],
    rho: u128,
    prefix: &[u128],
) -> Result<SumcheckRound> {
    let remaining = layout.mu - prefix.len() - 1;
    let mut evaluations = [0; 5];
    for (x, result) in evaluations.iter_mut().enumerate() {
        for tail in 0..(1usize << remaining) {
            let mut point = prefix.to_vec();
            point.push(x as u128);
            point.extend((0..remaining).map(|i| ((tail >> (remaining - 1 - i)) & 1) as u128));
            *result = field::add(
                *result,
                polynomial_value(ctx, layout, tables, tau, rho, &point)?,
                ctx.q,
            );
        }
    }
    Ok(SumcheckRound {
        coefficients: field::interpolate_four(evaluations, ctx.q).to_vec(),
    })
}
fn ring_scalar_eval(ctx: &RingContext, ring: &Ring, point: &[u128]) -> Result<u128> {
    ctx.validate(ring)?;
    mle_scalar(ctx, &ring.0, point)
}
fn validate_first(params: &ProtocolParams, first: &FirstMessage) -> Result<()> {
    validate_commitment(
        &params.ring,
        &first.digit_commitment,
        params.commitment_rank,
    )?;
    if first.inputs_at_old.len() != params.fold_arity + 1 {
        return Err(err("first evaluation count"));
    }
    for r in std::iter::once(&first.digit_at_old)
        .chain(std::iter::once(&first.folded_at_old))
        .chain(first.inputs_at_old.iter())
    {
        params.ring.validate(r)?;
    }
    Ok(())
}
fn check_round(ctx: &RingContext, round: &SumcheckRound, claim: u128) -> Result<()> {
    if round.coefficients.is_empty() || round.coefficients.len() > 5 {
        return Err(err("sumcheck round degree exceeds four"));
    }
    field::canonical(&round.coefficients, ctx.q)?;
    if field::add(
        field::eval(&round.coefficients, 0, ctx.q),
        field::eval(&round.coefficients, 1, ctx.q),
        ctx.q,
    ) != claim
    {
        return Err(err("sumcheck endpoint sum"));
    }
    Ok(())
}
fn check_terminal(
    params: &ProtocolParams,
    layout: &Layout,
    tau: &[u128],
    rho: u128,
    point: &[u128],
    claim: u128,
    message: &TerminalMessage,
) -> Result<()> {
    let ctx = &params.ring;
    if message.inputs_at_new.len() != params.fold_arity + 1 {
        return Err(err("terminal evaluation count"));
    }
    ctx.validate(&message.side_at_new)?;
    let r2 = &point[layout.ell_hat..];
    let yd = ring_scalar_eval(ctx, &message.digit_at_new, r2)?;
    let ym = ring_scalar_eval(ctx, &message.folded_at_new, r2)?;
    let ys = message
        .inputs_at_new
        .iter()
        .map(|r| ring_scalar_eval(ctx, r, r2))
        .collect::<Result<Vec<_>>>()?;
    if scalar_equation(ctx, layout, tau, rho, point, yd, ym, &ys)? != claim {
        return Err(err("sumcheck terminal scalar equation"));
    }
    Ok(())
}

fn folded_claims(
    ctx: &RingContext,
    inputs: &RangeInputs,
    side: &RangeAccumulator,
    first: &FirstMessage,
    terminal: &TerminalMessage,
    coefficients: &[Ring],
) -> Result<(Commitment, Ring, Ring)> {
    let mut commitments = vec![
        first.digit_commitment.clone(),
        inputs.folded.commitment.clone(),
        inputs.incoming.commitment.clone(),
    ];
    commitments.extend(inputs.fresh.iter().cloned());
    let delta = combine_commitments(ctx, coefficients, &commitments)?;
    let commitment = combine_commitments(
        ctx,
        &[ctx.one(), ctx.one()],
        &[side.commitment.clone(), delta],
    )?;
    let old = std::iter::once(&first.digit_at_old)
        .chain(std::iter::once(&first.folded_at_old))
        .chain(first.inputs_at_old.iter());
    let new = std::iter::once(&terminal.digit_at_new)
        .chain(std::iter::once(&terminal.folded_at_new))
        .chain(terminal.inputs_at_new.iter());
    let mut u = side.value.clone();
    let mut v = terminal.side_at_new.clone();
    for ((c, a), b) in coefficients.iter().zip(old).zip(new) {
        u = ctx.add(&u, &ctx.mul(c, a)?)?;
        v = ctx.add(&v, &ctx.mul(c, b)?)?;
    }
    Ok((commitment, u, v))
}
fn check_line(
    ctx: &RingContext,
    layout: &Layout,
    line: &LineMessage,
    u: &Ring,
    v: &Ring,
) -> Result<()> {
    if line.coefficients.is_empty() || line.coefficients.len() > layout.ell_hat + 1 {
        return Err(err("line polynomial degree"));
    }
    for c in &line.coefficients {
        ctx.validate(c)?;
    }
    if evaluate_univariate(ctx, &line.coefficients, &ctx.zero())? != *u
        || evaluate_univariate(ctx, &line.coefficients, &ctx.one())? != *v
    {
        return Err(err("line polynomial endpoints"));
    }
    Ok(())
}
fn finish(
    ctx: &RingContext,
    commitment: Commitment,
    old: &[u128],
    new: &[u128],
    line: &LineMessage,
    alpha: u128,
) -> Result<RangeAccumulator> {
    let point = old
        .iter()
        .zip(new)
        .map(|(a, b)| ctx.fadd(ctx.fmul(ctx.fsub(1, alpha), *a), ctx.fmul(alpha, *b)))
        .collect();
    Ok(RangeAccumulator {
        commitment,
        point,
        value: evaluate_univariate(ctx, &line.coefficients, &ctx.constant(alpha as i128))?,
    })
}

/// Prove the range statement using base-field interactive challenges.
/// Returns a deferred side accumulator and its integer witness.
pub fn prove(
    params: &ProtocolParams,
    extended_key: &CommitmentKey,
    inputs: &RangeInputs,
    side: &RangeAccumulator,
    witnesses: &RangeWitnesses,
    transcript: &mut impl Transcript,
) -> Result<(RangeProof, RangeAccumulator, Witness)> {
    let layout = Layout::new(params)?;
    let ctx = &params.ring;
    validate_public(params, extended_key, inputs, side, &layout)?;
    if witnesses.fresh.len() != params.fold_arity {
        return Err(err("fresh witness count"));
    }
    check_witness(
        ctx,
        &witnesses.incoming,
        params.witness_width,
        params.main_bound,
    )?;
    check_witness(
        ctx,
        &witnesses.folded,
        params.witness_width,
        params.folded_bound,
    )?;
    for w in &witnesses.fresh {
        check_witness(ctx, w, params.witness_width, 1)?;
    }
    // The coordinator owns the current cycle count. This module enforces the
    // declared global horizon; the coordinator applies its tighter per-cycle bound.
    let max_side = params
        .delta()?
        .checked_mul(params.max_cycles as i128)
        .ok_or(Error::ArithmeticOverflow)?;
    check_witness(ctx, &witnesses.side, layout.extended_width, max_side)?;
    let incoming = pad_witness(ctx, &witnesses.incoming, layout.extended_width)?;
    let folded = pad_witness(ctx, &witnesses.folded, layout.extended_width)?;
    let fresh = witnesses
        .fresh
        .iter()
        .map(|w| pad_witness(ctx, w, layout.extended_width))
        .collect::<Result<Vec<_>>>()?;
    let all = std::iter::once(&incoming)
        .chain(fresh.iter())
        .cloned()
        .collect::<Vec<_>>();
    for (w, c) in all
        .iter()
        .zip(std::iter::once(&inputs.incoming.commitment).chain(inputs.fresh.iter()))
    {
        if extended_key.commit(ctx, w)? != *c {
            return Err(err("input opening mismatch"));
        }
    }
    if extended_key.commit(ctx, &folded)? != inputs.folded.commitment
        || extended_key.commit(ctx, &witnesses.side)? != side.commitment
    {
        return Err(err("folded or side opening mismatch"));
    }
    let side_ring = embed_witness(ctx, &witnesses.side)?;
    if mle_ring(ctx, &side_ring, &side.point)? != side.value {
        return Err(err("side evaluation mismatch"));
    }
    let digits = pack_digits(ctx, &layout, &witnesses.incoming, &witnesses.folded)?;
    let digit_ring = embed_witness(ctx, &digits)?;
    let folded_ring = embed_witness(ctx, &folded)?;
    let input_rings = all
        .iter()
        .map(|w| embed_witness(ctx, w))
        .collect::<Result<Vec<_>>>()?;
    let first = FirstMessage {
        digit_commitment: extended_key.commit(ctx, &digits)?,
        digit_at_old: mle_ring(ctx, &digit_ring, &side.point)?,
        folded_at_old: mle_ring(ctx, &folded_ring, &side.point)?,
        inputs_at_old: input_rings
            .iter()
            .map(|w| mle_ring(ctx, w, &side.point))
            .collect::<Result<Vec<_>>>()?,
    };
    absorb_context(params, extended_key, inputs, side, transcript)?;
    transcript.absorb("rp/first", &first_bytes(&first))?;
    let (tau, rho) = batch(ctx, &layout, transcript)?;
    let tables = Tables {
        digit: coefficient_table(ctx, &digits)?,
        folded: coefficient_table(ctx, &folded)?,
        inputs: all
            .iter()
            .map(|w| coefficient_table(ctx, w))
            .collect::<Result<Vec<_>>>()?,
    };
    let mut point = Vec::new();
    let mut rounds = Vec::new();
    let mut claim = 0;
    for _ in 0..layout.mu {
        let round = round_polynomial(ctx, &layout, &tables, &tau, rho, &point)?;
        check_round(ctx, &round, claim)?;
        transcript.absorb("rp/sumcheck", &encode_scalars(&round.coefficients))?;
        let r = scalar(ctx, transcript, "rp/sc-challenge")?;
        claim = field::eval(&round.coefficients, r, ctx.q);
        point.push(r);
        rounds.push(round);
    }
    let r1 = &point[..layout.ell_hat];
    let terminal = TerminalMessage {
        side_at_new: mle_ring(ctx, &side_ring, r1)?,
        digit_at_new: mle_ring(ctx, &digit_ring, r1)?,
        folded_at_new: mle_ring(ctx, &folded_ring, r1)?,
        inputs_at_new: input_rings
            .iter()
            .map(|w| mle_ring(ctx, w, r1))
            .collect::<Result<Vec<_>>>()?,
    };
    check_terminal(params, &layout, &tau, rho, &point, claim, &terminal)?;
    transcript.absorb("rp/terminal", &terminal_bytes(&terminal))?;
    let (chi_int, chi_ring) = chi(params, transcript)?;
    let (commitment, u, v) = folded_claims(ctx, inputs, side, &first, &terminal, &chi_ring)?;
    let mut vectors = vec![digits, folded];
    vectors.extend(all);
    let mut coefficients = vec![vec![0; ctx.n]];
    coefficients[0][0] = 1;
    coefficients.extend(chi_int);
    let mut full_vectors = vec![witnesses.side.clone()];
    full_vectors.extend(vectors);
    let next_witness = combine_witnesses(ctx, &coefficients, &full_vectors)?;
    let actual_bound = witness_norm(&witnesses.side)?
        .checked_add(params.delta()?)
        .ok_or(Error::ArithmeticOverflow)?;
    if witness_norm(&next_witness)? > actual_bound {
        return Err(Error::BoundExceeded("side fold growth".into()));
    }
    check_witness(ctx, &next_witness, layout.extended_width, max_side)?;
    let line = LineMessage {
        coefficients: line_polynomial(ctx, &embed_witness(ctx, &next_witness)?, &side.point, r1)?,
    };
    check_line(ctx, &layout, &line, &u, &v)?;
    transcript.absorb("rp/line", &encode_rings(&line.coefficients))?;
    let alpha = scalar(ctx, transcript, "rp/line-challenge")?;
    let state = finish(ctx, commitment, &side.point, r1, &line, alpha)?;
    Ok((
        RangeProof {
            first,
            rounds,
            terminal,
            line,
        },
        state,
        next_witness,
    ))
}

/// Verify every immediate Figure 5 equation. The returned state remains deferred.
pub fn verify(
    params: &ProtocolParams,
    extended_key: &CommitmentKey,
    inputs: &RangeInputs,
    side: &RangeAccumulator,
    proof: &RangeProof,
    transcript: &mut impl Transcript,
) -> Result<RangeAccumulator> {
    let layout = Layout::new(params)?;
    let ctx = &params.ring;
    validate_public(params, extended_key, inputs, side, &layout)?;
    validate_first(params, &proof.first)?;
    if proof.rounds.len() != layout.mu {
        return Err(err("sumcheck round count"));
    }
    absorb_context(params, extended_key, inputs, side, transcript)?;
    transcript.absorb("rp/first", &first_bytes(&proof.first))?;
    let (tau, rho) = batch(ctx, &layout, transcript)?;
    let mut claim = 0;
    let mut point = Vec::new();
    for round in &proof.rounds {
        check_round(ctx, round, claim)?;
        transcript.absorb("rp/sumcheck", &encode_scalars(&round.coefficients))?;
        let r = scalar(ctx, transcript, "rp/sc-challenge")?;
        claim = field::eval(&round.coefficients, r, ctx.q);
        point.push(r);
    }
    check_terminal(params, &layout, &tau, rho, &point, claim, &proof.terminal)?;
    transcript.absorb("rp/terminal", &terminal_bytes(&proof.terminal))?;
    let (_, chi_ring) = chi(params, transcript)?;
    let (commitment, u, v) =
        folded_claims(ctx, inputs, side, &proof.first, &proof.terminal, &chi_ring)?;
    check_line(ctx, &layout, &proof.line, &u, &v)?;
    transcript.absorb("rp/line", &encode_rings(&proof.line.coefficients))?;
    let alpha = scalar(ctx, transcript, "rp/line-challenge")?;
    finish(
        ctx,
        commitment,
        &side.point,
        &point[..layout.ell_hat],
        &proof.line,
        alpha,
    )
}

#[cfg(test)]
mod tests;
