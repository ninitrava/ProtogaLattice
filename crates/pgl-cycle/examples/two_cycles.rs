mod support;

use pgl_core::{witness_norm, Result};
use pgl_cycle::{prove_cycle, verify_cycle};

fn main() -> Result<()> {
    let fixture = support::Fixture::new()?;
    let context = fixture.context();
    let (mut public, mut private) = context.initialize()?;
    println!("ProtogaLattice v4: small-parameter interactive reference");
    println!("q=97, N=4; scripted challenges and deterministic fixture key");
    for round in 0..2 {
        let fresh = fixture.fresh(round);
        let commitments = fresh
            .iter()
            .map(|w| fixture.key.commit(&fixture.params.ring, w))
            .collect::<Result<Vec<_>>>()?;
        let mut prover_transcript = fixture.transcript()?;
        let mut verifier_transcript = fixture.transcript()?;
        let (proof, expected, next_private) = prove_cycle(
            &context,
            &public,
            &private,
            &commitments,
            &fresh,
            &mut prover_transcript,
        )?;
        let verified = verify_cycle(
            &context,
            &public,
            &commitments,
            &proof,
            &mut verifier_transcript,
        )?;
        assert_eq!(verified, expected);
        assert_eq!(prover_transcript.events(), verifier_transcript.events());
        assert_eq!(prover_transcript.remaining(), 0);
        assert_eq!(verifier_transcript.remaining(), 0);
        println!(
            "cycle {}: matching prover/verifier state; main norm={}, side norm={}",
            verified.state.cycles,
            witness_norm(&next_private.main)?,
            witness_norm(&next_private.range)?
        );
        public = verified.state;
        private = next_private;
    }
    println!("Output: pending main and range accumulators. No terminal decision performed.");
    Ok(())
}
