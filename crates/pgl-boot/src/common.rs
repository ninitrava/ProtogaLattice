use crate::BootProof;
use pgl_core::*;
use pgl_fold::{evaluate_quotients, validate_commitment, validate_quotients};

pub(crate) fn invalid(message: &str) -> Error {
    Error::InvalidProof(message.into())
}

/// Deterministic signed-magnitude base-b decomposition. Coefficient arithmetic
/// is over integers; no modular reduction is used to satisfy the digit bounds.
pub fn decompose(
    ctx: &RingContext,
    witness: &Witness,
    base: i128,
    arity: usize,
) -> Result<Vec<Witness>> {
    if base < 2 || arity == 0 {
        return Err(Error::InvalidParameter(
            "invalid decomposition base or arity".into(),
        ));
    }
    let mut result = vec![vec![vec![0i128; ctx.n]; witness.len()]; arity];
    for (coordinate, polynomial) in witness.iter().enumerate() {
        if polynomial.len() != ctx.n {
            return Err(Error::Dimension("decomposition coefficient count".into()));
        }
        for (index, value) in polynomial.iter().enumerate() {
            let mut magnitude = value.checked_abs().ok_or(Error::ArithmeticOverflow)?;
            let sign = value.signum();
            for digit in &mut result {
                digit[coordinate][index] = sign
                    .checked_mul(magnitude % base)
                    .ok_or(Error::ArithmeticOverflow)?;
                magnitude /= base;
            }
            if magnitude != 0 {
                return Err(Error::BoundExceeded("insufficient bootstrap digits".into()));
            }
        }
    }
    Ok(result)
}

pub(crate) fn powers(params: &ProtocolParams) -> Result<Vec<i128>> {
    let mut power = 1i128;
    let mut result = Vec::with_capacity(params.boot_arity);
    for j in 0..params.boot_arity {
        result.push(power);
        if j + 1 < params.boot_arity {
            power = power
                .checked_mul(params.base)
                .ok_or(Error::ArithmeticOverflow)?;
        }
    }
    Ok(result)
}

pub(crate) fn symbolic_coefficients(ctx: &RingContext, arity: usize) -> Result<Vec<MultiPoly>> {
    let ys = (0..arity)
        .map(|i| MultiPoly::variable(ctx, arity, i))
        .collect::<Result<Vec<_>>>()?;
    let mut result = vec![ys[0].clone()];
    for j in 1..arity {
        result.push(ys[j].sub(ctx, &ys[j - 1])?);
    }
    Ok(result)
}

pub(crate) fn integer_coefficients(ys: &[SmallChallenge]) -> Result<Vec<IntegerPolynomial>> {
    let mut result = vec![ys[0].clone()];
    for j in 1..ys.len() {
        result.push(
            ys[j]
                .iter()
                .zip(&ys[j - 1])
                .map(|(a, b)| a.checked_sub(*b).ok_or(Error::ArithmeticOverflow))
                .collect::<Result<_>>()?,
        );
    }
    Ok(result)
}

/// Enforce all immediate Figure 3 checks before the folding challenge is drawn.
pub(crate) fn validate_message(
    params: &ProtocolParams,
    incoming: &MainAccumulator,
    proof: &BootProof,
) -> Result<()> {
    let ctx = &params.ring;
    if proof.digit_commitments.len() != params.boot_arity
        || proof.digit_evaluations.len() != params.boot_arity
    {
        return Err(Error::Dimension("bootstrap digit message count".into()));
    }
    for commitment in &proof.digit_commitments {
        validate_commitment(params, commitment)?;
    }
    for evaluation in &proof.digit_evaluations {
        ctx.validate(evaluation)?;
    }
    validate_quotients(
        ctx,
        &proof.quotients,
        params.boot_arity,
        params.relation_degree,
    )?;
    let powers = powers(params)?;
    let modular_powers: Vec<_> = powers.iter().map(|b| ctx.constant(*b)).collect();
    if combine_commitments(ctx, &modular_powers, &proof.digit_commitments)? != incoming.commitment {
        return Err(invalid("bootstrap commitment recomposition failed"));
    }
    let mut prefix = 0i128;
    let mut point = Vec::with_capacity(powers.len());
    let mut error = ctx.zero();
    for ((power, modular), evaluation) in powers
        .iter()
        .zip(&modular_powers)
        .zip(&proof.digit_evaluations)
    {
        prefix = prefix
            .checked_add(*power)
            .ok_or(Error::ArithmeticOverflow)?;
        point.push(ctx.constant(prefix));
        error = ctx.add(&error, &ctx.mul(modular, evaluation)?)?;
    }
    // Positive correction: e = sum b^j e_j + P(D).
    error = ctx.add(&error, &evaluate_quotients(ctx, &proof.quotients, &point)?)?;
    if error != incoming.error {
        return Err(invalid("bootstrap nonlinear recomposition failed"));
    }
    Ok(())
}

pub(crate) fn absorb_message(proof: &BootProof, transcript: &mut impl Transcript) -> Result<()> {
    transcript.absorb(
        "boot/commitments",
        &encode_commitments(&proof.digit_commitments),
    )?;
    transcript.absorb("boot/evaluations", &encode_rings(&proof.digit_evaluations))?;
    transcript.absorb("boot/K", &encode_polynomials(&proof.quotients))
}

pub(crate) fn sample(
    params: &ProtocolParams,
    transcript: &mut impl Transcript,
) -> Result<Vec<SmallChallenge>> {
    (0..params.boot_arity)
        .map(|_| {
            let value = transcript.challenge_small("boot/y")?;
            validate_small(&params.ring, &value, params.challenge_l1_bound)?;
            Ok(value)
        })
        .collect()
}

pub(crate) fn output(
    params: &ProtocolParams,
    incoming: &MainAccumulator,
    proof: &BootProof,
    y: &[SmallChallenge],
) -> Result<(MainAccumulator, Vec<IntegerPolynomial>)> {
    let ctx = &params.ring;
    let coefficients = integer_coefficients(y)?;
    let modular = coefficients
        .iter()
        .map(|c| ctx.from_integer(c))
        .collect::<Result<Vec<_>>>()?;
    let point = y
        .iter()
        .map(|c| ctx.from_integer(c))
        .collect::<Result<Vec<_>>>()?;
    let mut error = evaluate_quotients(ctx, &proof.quotients, &point)?;
    for (coefficient, evaluation) in modular.iter().zip(&proof.digit_evaluations) {
        error = ctx.add(&error, &ctx.mul(coefficient, evaluation)?)?;
    }
    Ok((
        MainAccumulator {
            commitment: combine_commitments(ctx, &modular, &proof.digit_commitments)?,
            beta: incoming.beta.clone(),
            error,
        },
        coefficients,
    ))
}
