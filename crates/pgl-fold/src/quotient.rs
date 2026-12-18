use crate::common::{invalid, is_zero};
use pgl_core::*;

/// Number of pairs (r,s) with 0 <= r <= s < variables.
pub fn quotient_count(variables: usize) -> Result<usize> {
    variables
        .checked_add(1)
        .and_then(|next| variables.checked_mul(next))
        .map(|v| v / 2)
        .ok_or(Error::ArithmeticOverflow)
}

/// Canonical division by Z_rs=Y_r(1-Y_s), with graded lexicographic
/// leading terms and lexicographically ordered divisors. A nonzero remainder
/// is rejected. Ring coefficients require no inversion because each divisor
/// has unit leading coefficient -1.
pub fn divide_ideal(ctx: &RingContext, polynomial: &MultiPoly) -> Result<Vec<MultiPoly>> {
    polynomial.validate(ctx)?;
    let k = polynomial.variables;
    let mut quotients = vec![MultiPoly::zero(k); quotient_count(k)?];
    let mut remaining = polynomial.terms.clone();
    remaining.retain(|_, value| !is_zero(ctx, value));
    loop {
        let leading = remaining
            .keys()
            .max_by(|a, b| {
                a.iter()
                    .sum::<usize>()
                    .cmp(&b.iter().sum::<usize>())
                    .then(a.cmp(b))
            })
            .cloned();
        let Some(monomial) = leading else { break };
        if monomial.iter().sum::<usize>() < 2 {
            return Err(invalid(
                "polynomial has a nonzero remainder modulo the folding ideal",
            ));
        }
        let coefficient = remaining
            .remove(&monomial)
            .expect("selected existing monomial");
        let mut selected = None;
        let mut index = 0;
        'pairs: for r in 0..k {
            for s in r..k {
                if monomial[r] >= 1 && monomial[s] >= if r == s { 2 } else { 1 } {
                    selected = Some((index, r, s));
                    break 'pairs;
                }
                index += 1;
            }
        }
        let (index, r, s) = selected.ok_or_else(|| invalid("missing quadratic divisor"))?;
        let mut q_monomial = monomial.clone();
        q_monomial[r] -= 1;
        q_monomial[s] -= 1;
        let neg = ctx.sub(&ctx.zero(), &coefficient)?;
        add_term(ctx, &mut quotients[index], q_monomial, neg)?;
        // c*M*Y_r*Y_s = c*M*Y_r - c*M*Z_rs.
        let mut lower = monomial;
        lower[s] -= 1;
        let old = remaining.remove(&lower).unwrap_or_else(|| ctx.zero());
        let next = ctx.add(&old, &coefficient)?;
        if !is_zero(ctx, &next) {
            remaining.insert(lower, next);
        }
    }
    Ok(quotients)
}

fn add_term(ctx: &RingContext, p: &mut MultiPoly, monomial: Vec<usize>, value: Ring) -> Result<()> {
    let old = p.terms.remove(&monomial).unwrap_or_else(|| ctx.zero());
    let next = ctx.add(&old, &value)?;
    if !is_zero(ctx, &next) {
        p.terms.insert(monomial, next);
    }
    Ok(())
}

pub fn validate_quotients(
    ctx: &RingContext,
    quotients: &[MultiPoly],
    variables: usize,
    relation_degree: usize,
) -> Result<()> {
    if quotients.len() != quotient_count(variables)? {
        return Err(Error::Dimension(
            "incorrect number of quotient polynomials".into(),
        ));
    }
    for quotient in quotients {
        quotient.validate(ctx)?;
        if quotient.variables != variables {
            return Err(Error::Dimension("incorrect quotient variable count".into()));
        }
        let nonzero = quotient.terms.values().any(|value| !is_zero(ctx, value));
        if nonzero && (relation_degree < 2 || quotient.degree() > relation_degree - 2) {
            return Err(invalid("quotient degree exceeds d-2"));
        }
    }
    Ok(())
}

/// Evaluate sum_rs K_rs(y) Y_r(1-Y_s). Call validate_quotients before
/// consuming a verifier challenge when checking an untrusted message.
pub fn evaluate_quotients(ctx: &RingContext, quotients: &[MultiPoly], y: &[Ring]) -> Result<Ring> {
    if quotients.len() != quotient_count(y.len())? {
        return Err(Error::Dimension(
            "incorrect quotient count at evaluation".into(),
        ));
    }
    for value in y {
        ctx.validate(value)?;
    }
    let mut result = ctx.zero();
    let mut index = 0;
    for r in 0..y.len() {
        for s in r..y.len() {
            let z = ctx.mul(&y[r], &ctx.sub(&ctx.one(), &y[s])?)?;
            result = ctx.add(&result, &ctx.mul(&quotients[index].evaluate(ctx, y)?, &z)?)?;
            index += 1;
        }
    }
    Ok(result)
}

/// Affine ring-polynomial witness map with integer witnesses reduced only
/// for constructing the relation polynomial, not for the actual witness update.
pub fn affine_witness(
    ctx: &RingContext,
    coefficients: &[MultiPoly],
    witnesses: &[Witness],
) -> Result<Vec<MultiPoly>> {
    if coefficients.is_empty() || coefficients.len() != witnesses.len() {
        return Err(Error::Dimension("affine witness coefficient count".into()));
    }
    let variables = coefficients[0].variables;
    let width = witnesses[0].len();
    let mut result = vec![MultiPoly::zero(variables); width];
    for (coefficient, witness) in coefficients.iter().zip(witnesses) {
        coefficient.validate(ctx)?;
        if coefficient.variables != variables || witness.len() != width {
            return Err(Error::Dimension("affine witness dimensions".into()));
        }
        let embedded = embed_witness(ctx, witness)?;
        for (out, value) in result.iter_mut().zip(embedded) {
            *out = out.add(ctx, &coefficient.scale(ctx, &value)?)?;
        }
    }
    Ok(result)
}
