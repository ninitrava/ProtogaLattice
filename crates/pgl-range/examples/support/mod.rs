//! Reuse the Figure 2 R1CS fixture and its independent folded-equation check.
#[path = "../../../pgl-fold/examples/support/mod.rs"]
mod fold;

use pgl_core::{
    paper_params::PaperProfile,
    sampling::{uniform_scalar, InteractiveTranscript, RandomSource},
    *,
};
use pgl_range::{Layout, RangeInputs, RangeWitnesses};

pub struct Fixture {
    pub params: ProtocolParams,
    pub extended_key: CommitmentKey,
    pub inputs: RangeInputs,
    pub witnesses: RangeWitnesses,
}

pub fn folded_fixture(
    profile: PaperProfile,
    width: usize,
    rng: &mut impl RandomSource,
) -> Result<Fixture> {
    let f = fold::random_fixture(profile, width, rng)?;
    let layout = Layout::new(&f.params)?;
    let ctx = &f.params.ring;

    // Sample the additional columns once. Both protocols use the same A.
    let mut extended_key = f.key.clone();
    for row in &mut extended_key.rows {
        for _ in width..layout.extended_width {
            let coefficients = (0..ctx.n)
                .map(|_| uniform_scalar(rng, ctx.q))
                .collect::<Result<_>>()?;
            row.push(Ring(coefficients));
        }
    }
    extended_key.ensure_prefix(&f.key)?;

    let mut prover = InteractiveTranscript::new(&f.params, rng)?;
    let (proof, expected, folded_witness) = pgl_fold::prove(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.witness,
        &f.fresh_commitments,
        &f.fresh_witnesses,
        &mut prover,
    )?;
    let mut verifier = prover.replay()?;
    let folded = pgl_fold::verify(
        &f.params,
        &f.key,
        &f.relation,
        &f.incoming,
        &f.fresh_commitments,
        &proof,
        &mut verifier,
    )?;
    if folded != expected || prover.events() != verifier.events() || verifier.remaining() != 0 {
        return Err(Error::InvalidProof("Figure 2 replay mismatch".into()));
    }
    fold::check_output(&f, &folded, &folded_witness)?;

    let inputs = RangeInputs {
        incoming: f.incoming,
        folded,
        fresh: f.fresh_commitments,
    };
    let witnesses = RangeWitnesses {
        incoming: f.witness,
        folded: folded_witness,
        fresh: f.fresh_witnesses,
        side: vec![vec![0; ctx.n]; layout.extended_width],
    };
    Ok(Fixture {
        params: f.params,
        extended_key,
        inputs,
        witnesses,
    })
}
