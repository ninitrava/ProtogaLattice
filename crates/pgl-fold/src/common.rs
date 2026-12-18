use crate::evaluate_quotients;
use pgl_core::*;

pub(crate) fn invalid(message: &str) -> Error {
    Error::InvalidProof(message.into())
}

pub(crate) fn is_zero(ctx: &RingContext, value: &Ring) -> bool {
    *value == ctx.zero()
}

/// Validate the shared ring-native relation and incoming public accumulator.
/// Standalone Figure 2 checks, performed before drawing challenges.
pub fn validate_public(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
) -> Result<()> {
    params.validate_fold()?;
    let ctx = &params.ring;
    key.validate(ctx)?;
    if key.width() != params.witness_width
        || key.rank() != params.commitment_rank
        || relation.witness_width() != params.witness_width
        || relation.row_count() == 0
        || relation.degree() > params.relation_degree
    {
        return Err(Error::Dimension(
            "key, relation, or parameter dimensions disagree".into(),
        ));
    }
    let t = beta_length(relation.row_count());
    if incoming.beta.len() != t {
        return Err(Error::Dimension("incoming beta length".into()));
    }
    validate_commitment(params, &incoming.commitment)?;
    ctx.validate(&incoming.error)?;
    for value in &incoming.beta {
        ctx.validate(value)?;
    }
    let zeros = vec![ctx.zero(); params.witness_width];
    let zero_rows = relation.evaluate(ctx, &zeros)?;
    if zero_rows.len() != relation.row_count() || zero_rows.iter().any(|v| !is_zero(ctx, v)) {
        return Err(Error::InvalidParameter(
            "relation must have the declared rows and satisfy f(0)=0".into(),
        ));
    }
    Ok(())
}

pub fn validate_commitment(params: &ProtocolParams, commitment: &Commitment) -> Result<()> {
    if commitment.0.len() != params.commitment_rank {
        return Err(Error::Dimension("commitment rank".into()));
    }
    for value in &commitment.0 {
        params.ring.validate(value)?;
    }
    Ok(())
}

/// Honest-input validation for a backbone prover; not a public decider API.
pub fn validate_main_witness(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    witness: &Witness,
    bound: i128,
) -> Result<()> {
    if witness.len() != params.witness_width {
        return Err(Error::Dimension("main witness width".into()));
    }
    if witness_norm(witness)? > bound {
        return Err(Error::BoundExceeded("main witness norm".into()));
    }
    if key.commit(&params.ring, witness)? != incoming.commitment {
        return Err(invalid("incoming witness does not open its commitment"));
    }
    let rows = relation.evaluate(&params.ring, &embed_witness(&params.ring, witness)?)?;
    if rows.len() != relation.row_count() {
        return Err(Error::Dimension("relation row count".into()));
    }
    if weighted_evaluation(&params.ring, &incoming.beta, &rows)? != incoming.error {
        return Err(invalid(
            "incoming witness does not satisfy its accumulated equation",
        ));
    }
    Ok(())
}

pub(crate) fn beta_length(rows: usize) -> usize {
    if rows <= 1 {
        0
    } else {
        (usize::BITS - (rows - 1).leading_zeros()) as usize
    }
}

pub(crate) fn check_fresh(params: &ProtocolParams, commitments: &[Commitment]) -> Result<()> {
    if commitments.len() != params.fold_arity {
        return Err(Error::Dimension("fresh commitment count".into()));
    }
    for commitment in commitments {
        validate_commitment(params, commitment)?;
    }
    Ok(())
}

/// Bind standalone backbone calls as well as calls made by the cycle coordinator.
pub fn absorb_public(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    fresh: &[Commitment],
    label: &'static str,
    transcript: &mut impl Transcript,
) -> Result<()> {
    let mut data = b"PGLv4/Figure2/u128-v2".to_vec();
    let domain = transcript.domain_descriptor();
    data.extend_from_slice(&(domain.len() as u64).to_le_bytes());
    data.extend_from_slice(&domain);
    data.extend_from_slice(&params.ring.q.to_le_bytes());
    for value in [
        params.ring.n,
        params.witness_width,
        params.commitment_rank,
        params.fold_arity,
        params.boot_arity,
        params.relation_degree,
    ] {
        data.extend_from_slice(&(value as u64).to_le_bytes());
    }
    for value in [
        params.fresh_bound,
        params.main_bound,
        params.folded_bound,
        params.base,
        params.challenge_l1_bound,
        params.challenge_coefficient_bound,
    ] {
        data.extend_from_slice(&value.to_le_bytes());
    }
    data.extend_from_slice(&params.max_cycles.to_le_bytes());
    let descriptor = relation.descriptor(&params.ring)?;
    data.extend_from_slice(&(descriptor.len() as u64).to_le_bytes());
    data.extend_from_slice(&descriptor);
    data.extend_from_slice(&(key.rows.len() as u64).to_le_bytes());
    for row in &key.rows {
        data.extend_from_slice(&encode_rings(row));
    }
    data.extend_from_slice(&encode_commitments(std::slice::from_ref(
        &incoming.commitment,
    )));
    data.extend_from_slice(&encode_rings(&incoming.beta));
    data.extend_from_slice(&encode_rings(std::slice::from_ref(&incoming.error)));
    data.extend_from_slice(&encode_commitments(fresh));
    transcript.absorb(label, &data)
}

pub(crate) fn small(
    params: &ProtocolParams,
    label: &'static str,
    transcript: &mut impl Transcript,
) -> Result<SmallChallenge> {
    let result = transcript.challenge_small(label)?;
    validate_small(&params.ring, &result, params.challenge_l1_bound)?;
    if result
        .iter()
        .any(|c| c.unsigned_abs() > params.challenge_coefficient_bound as u128)
    {
        return Err(Error::BoundExceeded(
            "small challenge coefficient bound".into(),
        ));
    }
    Ok(result)
}

pub(crate) fn rerandomization_challenge(
    params: &ProtocolParams,
    label: &'static str,
    transcript: &mut impl Transcript,
) -> Result<Ring> {
    let result = transcript.challenge_ring(label)?;
    params.ring.validate(&result)?;
    Ok(result)
}

pub(crate) fn delta_vector(ctx: &RingContext, delta: &Ring, t: usize) -> Result<Vec<Ring>> {
    let mut result = Vec::with_capacity(t);
    let mut power = delta.clone();
    for _ in 0..t {
        result.push(power.clone());
        power = ctx.mul(&power, &power)?;
    }
    Ok(result)
}

pub(crate) fn rerandomization_coefficients(
    ctx: &RingContext,
    beta: &[Ring],
    delta: &[Ring],
    rows: &[Ring],
) -> Result<Vec<Ring>> {
    let t = beta.len();
    let mut result = vec![ctx.zero(); t + 1];
    for (index, row) in rows.iter().enumerate() {
        let mut weight = vec![ctx.one()];
        for j in 0..t {
            if (index >> (t - 1 - j)) & 1 == 1 {
                let mut next = vec![ctx.zero(); weight.len() + 1];
                for (degree, coefficient) in weight.iter().enumerate() {
                    next[degree] = ctx.add(&next[degree], &ctx.mul(coefficient, &beta[j])?)?;
                    next[degree + 1] =
                        ctx.add(&next[degree + 1], &ctx.mul(coefficient, &delta[j])?)?;
                }
                weight = next;
            }
        }
        for (degree, coefficient) in weight.iter().enumerate() {
            result[degree] = ctx.add(&result[degree], &ctx.mul(coefficient, row)?)?;
        }
    }
    Ok(result)
}

pub(crate) fn update_beta(
    ctx: &RingContext,
    beta: &[Ring],
    delta: &[Ring],
    alpha: &Ring,
) -> Result<Vec<Ring>> {
    beta.iter()
        .zip(delta)
        .map(|(b, d)| ctx.add(b, &ctx.mul(alpha, d)?))
        .collect()
}

pub(crate) fn symbolic_coefficients(ctx: &RingContext, k: usize) -> Result<Vec<MultiPoly>> {
    let ys: Vec<_> = (0..k)
        .map(|i| MultiPoly::variable(ctx, k, i))
        .collect::<Result<_>>()?;
    let mut result = vec![ys[0].clone()];
    for j in 1..k {
        result.push(ys[j].sub(ctx, &ys[j - 1])?);
    }
    result.push(MultiPoly::constant(k, ctx.one()).sub(ctx, &ys[k - 1])?);
    Ok(result)
}

pub(crate) fn fold_coefficients(
    ctx: &RingContext,
    ys: &[SmallChallenge],
) -> Result<Vec<IntegerPolynomial>> {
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
    let mut last = vec![0i128; ctx.n];
    last[0] = 1;
    for (out, y) in last.iter_mut().zip(ys.last().unwrap()) {
        *out = out.checked_sub(*y).ok_or(Error::ArithmeticOverflow)?;
    }
    result.push(last);
    Ok(result)
}

pub(crate) fn output(
    params: &ProtocolParams,
    incoming: &MainAccumulator,
    fresh: &[Commitment],
    beta: Vec<Ring>,
    f_alpha: &Ring,
    quotients: &[MultiPoly],
    y: &[SmallChallenge],
) -> Result<(MainAccumulator, Vec<IntegerPolynomial>)> {
    let ctx = &params.ring;
    let coefficients = fold_coefficients(ctx, y)?;
    let modular: Vec<_> = coefficients
        .iter()
        .map(|c| ctx.from_integer(c))
        .collect::<Result<_>>()?;
    let mut commitments = vec![incoming.commitment.clone()];
    commitments.extend_from_slice(fresh);
    let y_ring: Vec<_> = y
        .iter()
        .map(|c| ctx.from_integer(c))
        .collect::<Result<_>>()?;
    let error = ctx.add(
        &ctx.mul(&y_ring[0], f_alpha)?,
        &evaluate_quotients(ctx, quotients, &y_ring)?,
    )?;
    Ok((
        MainAccumulator {
            commitment: combine_commitments(ctx, &modular, &commitments)?,
            beta,
            error,
        },
        coefficients,
    ))
}
