//! Scalar arithmetic for the base-field range proof, with wide intermediates.
use crate::{err, Result};

pub(crate) fn add(a: u128, b: u128, q: u128) -> u128 {
    ((a as u128 + b as u128) % q as u128) as u128
}
pub(crate) fn sub(a: u128, b: u128, q: u128) -> u128 {
    ((a as u128 + q as u128 - b as u128) % q as u128) as u128
}
pub(crate) fn mul(a: u128, b: u128, q: u128) -> u128 {
    (a as u128 * b as u128 % q as u128) as u128
}
pub(crate) fn pow(mut a: u128, mut n: u128, q: u128) -> u128 {
    let mut r = 1;
    while n != 0 {
        if n & 1 != 0 {
            r = mul(r, a, q);
        }
        a = mul(a, a, q);
        n >>= 1;
    }
    r
}
pub(crate) fn eval(poly: &[u128], x: u128, q: u128) -> u128 {
    poly.iter().rev().fold(0, |v, c| add(mul(v, x, q), *c, q))
}
pub(crate) fn canonical(values: &[u128], q: u128) -> Result<()> {
    if values.iter().any(|v| *v >= q) {
        Err(err("noncanonical field value"))
    } else {
        Ok(())
    }
}

/// Interpolate a degree-at-most-four polynomial at 0,1,2,3,4.
pub(crate) fn interpolate_four(values: [u128; 5], q: u128) -> [u128; 5] {
    let mut result = [0; 5];
    for i in 0..5 {
        let mut basis = vec![1];
        let mut denominator = 1;
        for j in 0..5 {
            if j == i {
                continue;
            }
            let mut next = vec![0; basis.len() + 1];
            for (p, c) in basis.iter().enumerate() {
                next[p] = sub(next[p], mul(*c, j as u128, q), q);
                next[p + 1] = add(next[p + 1], *c, q);
            }
            basis = next;
            denominator = mul(denominator, sub(i as u128, j as u128, q), q);
        }
        let factor = mul(values[i], pow(denominator, q - 2, q), q);
        for (r, b) in result.iter_mut().zip(basis) {
            *r = add(*r, mul(factor, b, q), q);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degree_four_interpolation() {
        let poly = [6, 17, 28, 39, 50];
        let values = std::array::from_fn(|i| eval(&poly, i as u128, 97));
        assert_eq!(interpolate_four(values, 97), poly);
    }
}
