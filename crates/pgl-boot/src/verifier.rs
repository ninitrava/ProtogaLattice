use crate::common::*;
use crate::BootProof;
use pgl_core::*;
use pgl_fold::{absorb_public, validate_public};

pub fn verify(
    params: &ProtocolParams,
    key: &CommitmentKey,
    relation: &impl Relation,
    incoming: &MainAccumulator,
    proof: &BootProof,
    transcript: &mut impl Transcript,
) -> Result<MainAccumulator> {
    validate_public(params, key, relation, incoming)?;
    absorb_public(
        params,
        key,
        relation,
        incoming,
        &[],
        "boot/context",
        transcript,
    )?;
    validate_message(params, incoming, proof)?;
    absorb_message(proof, transcript)?;
    let y = sample(params, transcript)?;
    Ok(output(params, incoming, proof, &y)?.0)
}
