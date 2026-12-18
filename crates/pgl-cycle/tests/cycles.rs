#[path = "../examples/support/mod.rs"]
mod support;

use pgl_core::{embed_witness, mle_ring, weighted_evaluation, Relation, Result};
use pgl_cycle::{prove_cycle, verify_cycle};

#[test]
fn two_cycles_preserve_the_main_and_side_invariants() -> Result<()> {
    let f = support::Fixture::new()?;
    let context = f.context();
    let (mut public, mut private) = context.initialize()?;
    for round in 0..2 {
        let fresh = f.fresh(round);
        let commitments = fresh
            .iter()
            .map(|w| f.key.commit(&f.params.ring, w))
            .collect::<Result<Vec<_>>>()?;
        let mut pt = f.transcript()?;
        let mut vt = f.transcript()?;
        let (proof, expected, next_private) =
            prove_cycle(&context, &public, &private, &commitments, &fresh, &mut pt)?;
        let verified = verify_cycle(&context, &public, &commitments, &proof, &mut vt)?;
        assert_eq!(verified, expected);
        assert_eq!(pt.events(), vt.events());
        assert_eq!(pt.remaining(), 0);
        assert_eq!(vt.remaining(), 0);
        // Reference arithmetic assertions in tests, not a runtime decider API.
        let ring = &f.params.ring;
        assert_eq!(
            f.key.commit(ring, &next_private.main)?,
            verified.state.main.commitment
        );
        let rows = f
            .relation
            .evaluate(ring, &embed_witness(ring, &next_private.main)?)?;
        assert_eq!(
            weighted_evaluation(ring, &verified.state.main.beta, &rows)?,
            verified.state.main.error
        );
        assert_eq!(
            f.extended_key.commit(ring, &next_private.range)?,
            verified.state.range.commitment
        );
        assert_eq!(
            mle_ring(
                ring,
                &embed_witness(ring, &next_private.range)?,
                &verified.state.range.point
            )?,
            verified.state.range.value
        );
        public = verified.state;
        private = next_private;
    }
    let fresh = f.fresh(0);
    let commitments = fresh
        .iter()
        .map(|w| f.key.commit(&f.params.ring, w))
        .collect::<Result<Vec<_>>>()?;
    let mut exhausted = f.transcript()?;
    assert!(prove_cycle(
        &context,
        &public,
        &private,
        &commitments,
        &fresh,
        &mut exhausted
    )
    .is_err());
    assert!(exhausted.events().is_empty());
    Ok(())
}

#[test]
fn reject_excess_quotient_degree_and_changed_bootstrap_message() -> Result<()> {
    let f = support::Fixture::new()?;
    let context = f.context();
    let (public, private) = context.initialize()?;
    let fresh = f.fresh(0);
    let commitments = fresh
        .iter()
        .map(|w| f.key.commit(&f.params.ring, w))
        .collect::<Result<Vec<_>>>()?;
    let (proof, _, _) = prove_cycle(
        &context,
        &public,
        &private,
        &commitments,
        &fresh,
        &mut f.transcript()?,
    )?;
    let mut too_high = proof.clone();
    too_high.fold.quotients[0]
        .terms
        .insert(vec![1], f.params.ring.one());
    assert!(verify_cycle(
        &context,
        &public,
        &commitments,
        &too_high,
        &mut f.transcript()?
    )
    .is_err());
    let mut changed_boot = proof;
    changed_boot.boot.digit_evaluations[0] = f.params.ring.add(
        &changed_boot.boot.digit_evaluations[0],
        &f.params.ring.one(),
    )?;
    assert!(verify_cycle(
        &context,
        &public,
        &commitments,
        &changed_boot,
        &mut f.transcript()?
    )
    .is_err());
    assert_eq!(public, context.initialize()?.0);
    Ok(())
}

#[test]
fn reject_invalid_fresh_witness_and_modified_initialization() -> Result<()> {
    let f = support::Fixture::new()?;
    let context = f.context();
    let (public, private) = context.initialize()?;
    let mut fresh = f.fresh(0);
    fresh[0][0][0] = -1; // Ternary, but x^2-x != 0 over F97.
    let commitments = fresh
        .iter()
        .map(|w| f.key.commit(&f.params.ring, w))
        .collect::<Result<Vec<_>>>()?;
    assert!(prove_cycle(
        &context,
        &public,
        &private,
        &commitments,
        &fresh,
        &mut f.transcript()?
    )
    .is_err());
    let mut changed = public.clone();
    changed.main.error = f.params.ring.one();
    assert!(prove_cycle(
        &context,
        &changed,
        &private,
        &commitments,
        &fresh,
        &mut f.transcript()?
    )
    .is_err());
    Ok(())
}
