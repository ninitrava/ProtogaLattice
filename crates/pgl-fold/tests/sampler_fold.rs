#[path = "../examples/support/mod.rs"]
mod support;
use pgl_core::{crt_field::CrtField, paper_params::*, sampling::*, *};
use pgl_fold::*;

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
fn configured_uniform_sampler_round_trips_all_arities() {
    for profile in &PAPER_PROFILES[..3] {
        let f = support::fixture(*profile, 5).unwrap();
        let mut pt = InteractiveTranscript::new(&f.params, TestRng(137)).unwrap();
        let (proof, expected, witness) = prove(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.witness,
            &f.fresh_commitments,
            &f.fresh_witnesses,
            &mut pt,
        )
        .unwrap();
        let mut vt = pt.replay().unwrap();
        let got = verify(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.fresh_commitments,
            &proof,
            &mut vt,
        )
        .unwrap();
        assert_eq!(got, expected);
        assert_eq!(pt.events(), vt.events());
        support::check_output(&f, &got, &witness).unwrap();
    }
}

#[test]
fn coefficient_bound_is_checked_even_when_l1_bound_holds() {
    let f = support::fixture(PAPER_PROFILES[0], 3).unwrap();
    let field = CrtField::new(&f.params.ring).unwrap();
    let mut invalid = vec![0; 64];
    invalid[0] = 4;
    // ||c||_1=4 <=48, but ||c||_infinity=4 >3.
    let mut t = ScriptedTranscript::new(vec![
        Challenge::Ring(field.embed(&[1, 2, 3, 4]).unwrap()),
        Challenge::Ring(field.embed(&[5, 6, 7, 8]).unwrap()),
        Challenge::Small(invalid),
    ]);
    assert!(matches!(
        prove(
            &f.params,
            &f.key,
            &f.relation,
            &f.incoming,
            &f.witness,
            &f.fresh_commitments,
            &f.fresh_witnesses,
            &mut t
        ),
        Err(Error::BoundExceeded(_))
    ));
}
