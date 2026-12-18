//! Portable scalar arithmetic for the pinned 70/74-bit primes.
//!
//! Every operand is canonical and q < 2^80. Three base-2^32 digits suffice.
//! Each Horner numerator is below 2^113, so no 148-bit product is truncated.
//! This reference backend is variable-time and uses no NTT or SIMD.

/// Multiply canonical residues modulo an odd q < 2^80.
pub fn mul_mod(a: u128, b: u128, q: u128) -> u128 {
    debug_assert!(q > 2 && q < (1u128 << 80) && a < q && b < q);
    if let Some(product) = a.checked_mul(b) {
        return product % q;
    }
    let mask = (1u128 << 32) - 1;
    let high = (a * (b >> 64)) % q;
    let middle = ((high << 32) + a * ((b >> 32) & mask)) % q;
    ((middle << 32) + a * (b & mask)) % q
}

pub(crate) fn pow_mod(mut a: u128, mut e: u128, q: u128) -> u128 {
    let mut result = 1;
    while e != 0 {
        if e & 1 != 0 {
            result = mul_mod(result, a, q);
        }
        e >>= 1;
        if e != 0 {
            a = mul_mod(a, a, q);
        }
    }
    result
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn certificate(q: u128, factors: &[crate::paper_params::PrimeCertificateFactor]) -> bool {
    let mut product = 1u128;
    for f in factors {
        if ![2, 3, 5, 7].contains(&f.prime) {
            return false;
        }
        let Some(power) = f.prime.checked_pow(f.exponent) else {
            return false;
        };
        let Some(next) = product.checked_mul(power) else {
            return false;
        };
        product = next;
        if pow_mod(f.witness, q - 1, q) != 1 {
            return false;
        }
        let x = pow_mod(f.witness, (q - 1) / f.prime, q);
        if gcd((x + q - 1) % q, q) != 1 {
            return false;
        }
    }
    product == q - 1
}

pub(crate) fn supported_prime(q: u128) -> bool {
    use crate::paper_params::{Q70, Q70_CERTIFICATE, Q74, Q74_CERTIFICATE};
    use std::sync::OnceLock;
    static CERT70: OnceLock<bool> = OnceLock::new();
    static CERT74: OnceLock<bool> = OnceLock::new();
    match q {
        Q70 => *CERT70.get_or_init(|| certificate(Q70, &Q70_CERTIFICATE)),
        Q74 => *CERT74.get_or_init(|| certificate(Q74, &Q74_CERTIFICATE)),
        3..=2_147_483_647 if q & 1 == 1 => {
            let mut d = 3;
            while d * d <= q {
                if q % d == 0 {
                    return false;
                }
                d += 2;
            }
            true
        }
        _ => false,
    }
}
