//! Appendix C.1. Limb blocks are the most significant bits of the MLE index.
use pgl_core::{Error, ProtocolParams, Result, RingContext, Witness};

/// Exact-sum balanced ternary weights. Only the last power of three may
/// need to be shortened to make the maximum representable integer exact.
pub fn ternary_gadget(bound: u128) -> Result<Vec<u128>> {
    if bound > i128::MAX as u128 {
        return Err(Error::ArithmeticOverflow);
    }
    let mut weights = Vec::new();
    let mut sum = 0;
    while sum < bound {
        let next = (2 * sum + 1).min(bound - sum);
        weights.push(next);
        sum += next;
    }
    Ok(weights)
}

/// Decompose from the most significant limb down. Prefer digit zero whenever
/// the preceding weights alone can represent the residual.
pub fn decompose_ternary(mut value: i128, weights: &[u128]) -> Result<Vec<i128>> {
    let mut sum = 0u128;
    for &w in weights {
        if w == 0 || w > 2 * sum + 1 {
            return Err(Error::InvalidParameter("invalid ternary gadget".into()));
        }
        sum = sum.checked_add(w).ok_or(Error::ArithmeticOverflow)?;
        if sum > i128::MAX as u128 {
            return Err(Error::ArithmeticOverflow);
        }
    }
    if value.unsigned_abs() > sum {
        return Err(Error::BoundExceeded("ternary gadget interval".into()));
    }
    let mut digits = vec![0; weights.len()];
    for (i, &w) in weights.iter().enumerate().rev() {
        sum -= w;
        if value.unsigned_abs() > sum {
            digits[i] = value.signum();
            value -= digits[i] * w as i128;
        }
    }
    debug_assert_eq!(value, 0);
    Ok(digits)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub gadget_incoming: Vec<u128>,
    pub gadget_folded: Vec<u128>,
    pub blocks: usize,
    pub h: usize,
    pub extended_width: usize,
    pub ell_hat: usize,
    pub mu: usize,
}

impl Layout {
    /// Figure 5 permits k = 0 and does not depend on the bootstrap base,
    /// the constraint degree, or the Figure 2 honest folding recurrence.
    pub fn new(params: &ProtocolParams) -> Result<Self> {
        let ctx = &params.ring;
        RingContext::new(ctx.q, ctx.n)?;
        if ctx.q <= 3
            || !params.witness_width.is_power_of_two()
            || params.commitment_rank == 0
            || params.fresh_bound != 1
            || params.main_bound < 0
            || params.folded_bound <= params.main_bound
            || params.folded_bound > (ctx.q / 2) as i128
            || params.challenge_l1_bound <= 0
            || params.challenge_coefficient_bound <= 0
            || params.max_cycles == 0
        {
            return Err(Error::InvalidParameter(
                "Figure 5 dimensions or bounds".into(),
            ));
        }
        params
            .fold_arity
            .checked_add(3)
            .ok_or(Error::ArithmeticOverflow)?;
        horizon_bound(params)?;
        let gadget_incoming = ternary_gadget(params.main_bound as u128)?;
        let gadget_folded = ternary_gadget(params.folded_bound as u128)?;
        let blocks = (gadget_incoming.len() + gadget_folded.len()).next_power_of_two();
        let extended_width = blocks
            .checked_mul(params.witness_width)
            .ok_or(Error::ArithmeticOverflow)?;
        let size = extended_width
            .checked_mul(ctx.n)
            .ok_or(Error::ArithmeticOverflow)?;
        Ok(Self {
            gadget_incoming,
            gadget_folded,
            blocks,
            h: blocks.trailing_zeros() as usize,
            extended_width,
            ell_hat: extended_width.trailing_zeros() as usize,
            mu: size.trailing_zeros() as usize,
        })
    }

    pub(crate) fn gadget_tables(&self) -> (Vec<u128>, Vec<u128>) {
        let mut a = vec![0; self.blocks];
        let mut b = a.clone();
        let start = self.gadget_incoming.len();
        a[..start].copy_from_slice(&self.gadget_incoming);
        b[start..start + self.gadget_folded.len()].copy_from_slice(&self.gadget_folded);
        (a, b)
    }
}

pub(crate) fn horizon_bound(params: &ProtocolParams) -> Result<i128> {
    params
        .delta()?
        .checked_mul(i128::from(params.max_cycles))
        .ok_or(Error::ArithmeticOverflow)
}

// The caller has already checked the dimensions and integer norms.
pub(crate) fn pack_digits(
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
            for (r, &value) in p.iter().enumerate() {
                for (i, d) in decompose_ternary(value, weights)?.into_iter().enumerate() {
                    packed[(start + i) * m + j][r] = d;
                }
            }
        }
    }
    Ok(packed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_intervals_and_boundaries() {
        for bound in 0..=128 {
            let g = ternary_gadget(bound).unwrap();
            assert_eq!(g.iter().sum::<u128>(), bound);
            for value in -(bound as i128)..=bound as i128 {
                let d = decompose_ternary(value, &g).unwrap();
                assert!(d.iter().all(|d| (-1..=1).contains(d)));
                assert_eq!(
                    d.iter().zip(&g).map(|(d, w)| *d * *w as i128).sum::<i128>(),
                    value
                );
            }
            assert!(decompose_ternary(bound as i128 + 1, &g).is_err());
            assert!(decompose_ternary(-(bound as i128) - 1, &g).is_err());
        }
        assert!(decompose_ternary(1, &[1, 4]).is_err());
        assert!(decompose_ternary(i128::MIN, &[1]).is_err());
    }
}
