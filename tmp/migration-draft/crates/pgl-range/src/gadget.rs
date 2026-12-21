//! Exact-sum ternary gadgets from the implementation specification, section 5.
use crate::{err, Result};

/// Positive weights whose signed subset sums are exactly `[-bound, bound]`.
pub fn ternary_gadget(bound: u64) -> Result<Vec<u64>> {
    if bound > i64::MAX as u64 {
        return Err(err("gadget bound exceeds signed reference domain"));
    }
    if bound == 0 {
        return Ok(Vec::new());
    }
    let target = (bound as u128) * 2 + 1;
    let mut power = 1u128;
    let mut tau = 0;
    while power < target {
        power *= 3;
        tau += 1;
    }
    let mut weights = Vec::with_capacity(tau);
    let mut sum = 0u64;
    let mut p = 1u64;
    for _ in 0..tau - 1 {
        weights.push(p);
        sum += p;
        p = p.checked_mul(3).ok_or(err("gadget overflow"))?;
    }
    weights.push(bound - sum);
    Ok(weights)
}

/// Deterministic decomposition; no floating-point logarithms or unchecked carries.
pub fn decompose_ternary(value: i128, weights: &[u64]) -> Result<Vec<i128>> {
    let mut prefix = Vec::with_capacity(weights.len() + 1);
    prefix.push(0i128);
    for &w in weights {
        let last = *prefix.last().unwrap();
        if w == 0 || (w as i128) > 2 * last + 1 {
            return Err(err("gadget has a coverage gap"));
        }
        prefix.push(last + w as i128);
    }
    if value < -*prefix.last().unwrap() || value > *prefix.last().unwrap() {
        return Err(err("value outside gadget interval"));
    }
    let mut remainder = value;
    let mut digits = vec![0; weights.len()];
    for i in (0..weights.len()).rev() {
        let digit = (-1i128..=1)
            .find(|d| (remainder - *d as i128 * weights[i] as i128).abs() <= prefix[i])
            .ok_or(err("gadget decomposition failed"))?;
        digits[i] = digit;
        remainder -= digit as i128 * weights[i] as i128;
    }
    if remainder != 0 {
        return Err(err("nonzero decomposition remainder"));
    }
    Ok(digits)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_intervals_and_boundaries() {
        for bound in 0..=128 {
            let g = ternary_gadget(bound).unwrap();
            assert_eq!(g.iter().sum::<u64>(), bound);
            for value in -(bound as i128)..=bound as i128 {
                let d = decompose_ternary(value, &g).unwrap();
                assert!(d.iter().all(|d| (-1..=1).contains(d)));
                assert_eq!(
                    d.iter()
                        .zip(&g)
                        .map(|(d, w)| *d as i128 * *w as i128)
                        .sum::<i128>(),
                    value as i128
                );
            }
            assert!(decompose_ternary(bound as i128 + 1, &g).is_err());
        }
        assert!(decompose_ternary(1, &[1, 4]).is_err());
    }
}
