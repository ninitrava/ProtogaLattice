use pgl_core::paper_params::*;

// Deliberately independent of the production modular-multiplication backend.
fn mul_mod(mut a: u128, mut b: u128, q: u128) -> u128 {
    let mut out = 0;
    while b != 0 {
        if b & 1 == 1 {
            out = (out + a) % q;
        }
        a = (a + a) % q;
        b >>= 1;
    }
    out
}
fn pow_mod(mut a: u128, mut e: u128, q: u128) -> u128 {
    let mut out = 1;
    while e != 0 {
        if e & 1 == 1 {
            out = mul_mod(out, a, q);
        }
        a = mul_mod(a, a, q);
        e >>= 1;
    }
    out
}
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[test]
fn exact_implementation_primes_have_complete_lucas_certificates() {
    for (q, bits, cert) in [(Q70, 70, Q70_CERTIFICATE), (Q74, 74, Q74_CERTIFICATE)] {
        assert_eq!(128 - q.leading_zeros(), bits);
        assert_eq!(q % 64, 33);
        let mut factorization = 1u128;
        for entry in cert {
            assert!([2, 3, 5, 7].contains(&entry.prime));
            factorization = factorization
                .checked_mul(entry.prime.pow(entry.exponent))
                .unwrap();
            assert_eq!(pow_mod(entry.witness, q - 1, q), 1);
            let x = pow_mod(entry.witness, (q - 1) / entry.prime, q);
            assert_eq!(gcd((x + q - 1) % q, q), 1);
        }
        assert_eq!(factorization, q - 1);
    }
}

#[test]
fn all_paper_profiles_close_the_integer_norm_cycle() {
    for profile in PAPER_PROFILES {
        let params = profile.protocol_params().unwrap();
        assert_eq!(
            params.witness_width * params.ring.n,
            1usize << profile.log2_scalar_witness_length
        );
        assert_eq!(profile.row_count(), params.witness_width);
        assert_eq!(
            params.main_bound,
            (2 * params.boot_arity as i128 - 1) * params.challenge_l1_bound * (params.base - 1)
        );
        let target = params.folded_bound + 1;
        assert!((params.base - 1).pow(params.boot_arity as u32) < target);
        assert!(target <= params.base.pow(params.boot_arity as u32));
        assert_eq!(
            params.folded_bound,
            [47_768_881, 47_768_977, 47_769_073][profile.fold_arity - 1]
        );
        assert_eq!(
            profile.beta_length(),
            if profile.log2_scalar_witness_length == 27 {
                21
            } else {
                24
            }
        );
    }
}
