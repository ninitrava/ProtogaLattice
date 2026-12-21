#[path = "../examples/support/mod.rs"]
mod support;
use pgl_core::{paper_params::*, sampling::RandomSource, *};
use pgl_range::*;

struct TestRng(u64);
impl RandomSource for TestRng {
    fn fill_bytes(&mut self, bytes: &mut [u8]) -> Result<()> {
        for b in bytes {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = (self.0 >> 56) as u8;
        }
        Ok(())
    }
}

#[test]
fn full_profiles_derive_exact_gadgets_and_round_counts() -> Result<()> {
    for profile in PAPER_PROFILES {
        let p = profile.protocol_params()?;
        let layout = Layout::new(&p)?;
        assert_eq!(layout.h, RANGE_EXTENSION_LOG_BLOCKS);
        assert_eq!(layout.blocks, 32);
        assert_eq!(layout.extended_width, 32 * p.witness_width);
        assert_eq!(layout.ell_hat, profile.beta_length() + 5);
        assert_eq!(layout.mu, profile.log2_scalar_witness_length as usize + 5);
        for (gadget, bound, length) in [
            (&layout.gadget_incoming, p.main_bound, MAIN_TERNARY_DIGITS),
            (&layout.gadget_folded, p.folded_bound, FOLDED_TERNARY_DIGITS),
        ] {
            assert_eq!(gadget.len(), length);
            assert_eq!(gadget.iter().sum::<u128>(), bound as u128);
            for x in [-bound, 1 - bound, -1, 0, 1, bound - 1, bound] {
                let digits = decompose_ternary(x, gadget)?;
                assert!(digits.iter().all(|d| d.unsigned_abs() <= 1));
                assert_eq!(
                    digits
                        .iter()
                        .zip(gadget)
                        .map(|(d, g)| *d * *g as i128)
                        .sum::<i128>(),
                    x
                );
            }
            assert!(decompose_ternary(bound + 1, gadget).is_err());
        }
    }
    Ok(())
}

#[test]
fn fold_then_batched_range_on_both_primes_and_all_arities() -> Result<()> {
    for &profile in &PAPER_PROFILES[..3] {
        let mut rng = TestRng(31);
        let f = support::folded_fixture(profile, 2, &mut rng)?;
        let p = &f.params;
        let layout = Layout::new(p)?;
        let side = initial_side(p)?;
        let mut pt = RangeTranscript::new(p, &mut rng)?;
        assert!(pt.replay().is_err());
        assert!(pt.challenge_scalar("rp/tau").is_err());
        let (proof, expected, opening) =
            prove(p, &f.extended_key, &f.inputs, &side, &f.witnesses, &mut pt)?;
        assert!(pt.complete());
        assert_eq!(proof.rounds.len(), 12);
        assert_eq!(proof.line.coefficients.len(), layout.ell_hat + 1);
        assert_eq!(pt.challenges().len(), 2 * layout.mu + p.fold_arity + 5);
        assert_eq!(
            pt.challenges()
                .iter()
                .filter(|x| matches!(x, Challenge::Small(_)))
                .count(),
            p.fold_arity + 3
        );
        assert!(pt
            .challenges()
            .iter()
            .any(|c| matches!(c, Challenge::Scalar(x) if *x > u64::MAX as u128)));
        let mut vt = pt.replay()?;
        let actual = verify(p, &f.extended_key, &f.inputs, &side, &proof, &mut vt)?;
        assert_eq!(expected, actual);
        assert_eq!(pt.events(), vt.events());
        assert_eq!(vt.remaining(), 0);
        validate_side_opening(p, &f.extended_key, &actual, &opening, p.delta()?)?;
        assert!(witness_norm(&opening)? > 0);
        assert!(validate_side_opening(p, &f.extended_key, &actual, &opening, 0).is_err());

        // Recompute the new point directly from the verifier's scalar tape.
        let Some(Challenge::Scalar(alpha)) = pt.challenges().last() else {
            panic!()
        };
        for (i, &coord) in actual.point.iter().enumerate() {
            let Challenge::Scalar(r) = pt.challenges()[layout.mu + 1 + i] else {
                panic!()
            };
            assert_eq!(coord, p.ring.fmul(r, *alpha));
        }
        assert!(pt.challenge_small("rp/chi").is_err());
    }
    Ok(())
}

#[test]
fn standalone_fold_layout_at_65536_coefficients() -> Result<()> {
    for (k, q, key_mib, delta) in [
        (1, Q70, 592, 47_768_928),
        (2, Q70, 608, 47_768_976),
        (3, Q74, 864, 47_769_024),
    ] {
        let mut params = PAPER_PROFILES[k - 1].protocol_params()?;
        assert_eq!((params.fold_arity, params.ring.q), (k, q));
        params.witness_width = 1_024;
        let layout = Layout::for_fold_inputs(&params)?;
        assert_eq!(layout.gadget_incoming.len(), 14);
        assert!(layout.gadget_folded.is_empty());
        assert_eq!(
            (
                layout.blocks,
                layout.extended_width,
                layout.ell_hat,
                layout.mu
            ),
            (16, 16_384, 14, 20)
        );
        assert_eq!(fold_input_delta(&params)?, delta);
        assert_eq!(initial_fold_input_side(&params)?.point.len(), 14);
        assert_eq!(
            layout.extended_width * params.commitment_rank * params.ring.n * 16,
            key_mib << 20
        );
    }
    Ok(())
}
