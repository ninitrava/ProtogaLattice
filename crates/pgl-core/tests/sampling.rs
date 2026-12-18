use pgl_core::{crt_field::CrtField, paper_params::*, sampling::*, *};
use std::collections::BTreeSet;
use std::io::{Cursor, Read};

struct Bytes(Cursor<Vec<u8>>);
impl RandomSource for Bytes {
    fn fill_bytes(&mut self, out: &mut [u8]) -> Result<()> {
        self.0
            .read_exact(out)
            .map_err(|_| Error::Randomness("test bytes exhausted".into()))
    }
}
struct TestRng(u64);
impl RandomSource for TestRng {
    fn fill_bytes(&mut self, out: &mut [u8]) -> Result<()> {
        for b in out {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = (self.0 >> 56) as u8;
        }
        Ok(())
    }
}

#[test]
fn exact_large_counts_match_independent_integer_results() {
    for (t, decimal) in [
        (46, "4176594038413647709108301286863083107841"),
        (47, "11731331851995564884584855409664584545793"),
        (48, "32256553525754840552958491706176053147137"),
    ] {
        let ball = BallSampler::new(64, 3, t).unwrap();
        assert_eq!(ball.cardinality().to_string(), decimal);
        assert!(ball.unrank(ball.cardinality()).is_err());
        // Check a rank using limb2 (strictly above the u128 range), and last rank.
        let mut rank = [0; 24];
        rank[16] = 1;
        assert!(ball.contains(&ball.unrank(Count192::from_le_bytes(rank)).unwrap()));
        let mut last = ball.cardinality().to_le_bytes();
        for byte in &mut last {
            let (next, borrow) = byte.overflowing_sub(1);
            *byte = next;
            if !borrow {
                break;
            }
        }
        assert!(ball.contains(&ball.unrank(Count192::from_le_bytes(last)).unwrap()));
        assert!(!ball.contains(&[i128::MIN; 64]));
        for _ in 0..8 {
            assert!(ball.contains(&ball.sample(&mut TestRng(17)).unwrap()));
        }
    }
}

#[test]
fn exhaustive_unranking_is_a_bijection_onto_tiny_balls() {
    for (n, c, t) in [(1, 0, 0), (3, 2, 3), (4, 1, 2)] {
        let ball = BallSampler::new(n, c, t).unwrap();
        let mut expected = BTreeSet::new();
        let base = 2 * c + 1;
        for mut word in 0..base.pow(n as u32) {
            let mut v = Vec::new();
            for _ in 0..n {
                v.push((word % base) as i128 - c as i128);
                word /= base;
            }
            if v.iter().map(|x| x.unsigned_abs()).sum::<u128>() <= t as u128 {
                expected.insert(v);
            }
        }
        assert_eq!(ball.cardinality().to_string(), expected.len().to_string());
        let actual: BTreeSet<_> = (0..expected.len())
            .map(|r| ball.unrank(Count192::from_u128(r as u128)).unwrap())
            .collect();
        assert_eq!(actual, expected);
    }
    assert!(BallSampler::new(65, 3, 48).is_err());
    assert!(BallSampler::new(64, 4, 48).is_err());
    assert!(BallSampler::new(64, 3, 49).is_err());
}

#[test]
fn rejection_sampling_masks_high_bits_and_rejects_the_modulus() {
    let mut bytes = Bytes(Cursor::new(vec![255, 98, 96]));
    assert_eq!(uniform_scalar(&mut bytes, 97).unwrap(), 96);
    assert_eq!(bytes.0.position(), 3);
    for q in [Q70, Q74] {
        let n = (128 - q.leading_zeros() as usize).div_ceil(8);
        let mut encoded = q.to_le_bytes()[..n].to_vec();
        let mut accepted = (q - 1).to_le_bytes()[..n].to_vec();
        accepted[n - 1] |= 0xc0; // Outside the 70/74-bit bitmask.
        encoded.extend(accepted);
        let mut source = Bytes(Cursor::new(encoded));
        assert_eq!(uniform_scalar(&mut source, q).unwrap(), q - 1);
        assert_eq!(source.0.position(), (2 * n) as u64);
    }
    let mut empty = Bytes(Cursor::new(Vec::new()));
    assert!(matches!(
        uniform_scalar(&mut empty, Q70),
        Err(Error::Randomness(_))
    ));
    assert!(matches!(
        BallSampler::new(64, 3, 48).unwrap().sample(&mut empty),
        Err(Error::Randomness(_))
    ));
    assert_eq!(
        BallSampler::new(4, 0, 0)
            .unwrap()
            .sample(&mut empty)
            .unwrap(),
        vec![0; 4]
    );
}

#[test]
fn live_transcript_enforces_schedule_domains_and_replays() {
    for profile in &PAPER_PROFILES[..3] {
        let p = profile.protocol_params().unwrap();
        let field = CrtField::new(&p.ring).unwrap();
        let ball = BallSampler::new(64, 3, 48).unwrap();
        let mut live = InteractiveTranscript::new(&p, TestRng(7654)).unwrap();
        assert!(live.replay().is_err());
        assert!(live.challenge_ring("fold/delta").is_err());
        assert!(live.challenge_small("fold/y").is_err());
        live.absorb("fold/context", b"context").unwrap();
        assert!(field.contains(&live.challenge_ring("fold/delta").unwrap()));
        assert!(live.challenge_ring("fold/alpha").is_err());
        live.absorb("fold/F", b"coefficients").unwrap();
        assert!(field.contains(&live.challenge_ring("fold/alpha").unwrap()));
        live.absorb("fold/K", b"quotients").unwrap();
        for _ in 0..p.fold_arity {
            assert!(ball.contains(&live.challenge_small("fold/y").unwrap()));
        }
        assert!(live.complete());
        assert!(live.challenge_small("fold/y").is_err());
        let mut replay = live.replay().unwrap();
        assert_eq!(replay.domain_descriptor(), live.domain_descriptor());
        replay.absorb("fold/context", b"context").unwrap();
        replay.challenge_ring("fold/delta").unwrap();
        replay.absorb("fold/F", b"coefficients").unwrap();
        replay.challenge_ring("fold/alpha").unwrap();
        replay.absorb("fold/K", b"quotients").unwrap();
        for _ in 0..p.fold_arity {
            replay.challenge_small("fold/y").unwrap();
        }
        assert_eq!(replay.events(), live.events());
        assert_eq!(replay.remaining(), 0);
    }
}
