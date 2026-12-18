use crate::{Context, CycleProof, PendingAccumulator, PublicState};
use pgl_core::{Commitment, Error, Relation, Result, Transcript};

/// Verify all immediate cycle checks from public data and protocol messages.
/// The returned relations remain pending; this is not a terminal decision.
pub fn verify_cycle<R: Relation, T: Transcript>(
    context: &Context<'_, R>,
    state: &PublicState,
    fresh: &[Commitment],
    proof: &CycleProof,
    transcript: &mut T,
) -> Result<PendingAccumulator> {
    context.validate_state(state, fresh)?;
    context.bind(state, fresh, transcript)?;
    let p = context.params;
    let folded = pgl_fold::verify(
        p,
        context.key,
        context.relation,
        &state.main,
        fresh,
        &proof.fold,
        transcript,
    )?;
    let main = pgl_boot::verify(
        p,
        context.key,
        context.relation,
        &folded,
        &proof.boot,
        transcript,
    )?;
    let inputs = pgl_range::RangeInputs {
        incoming: state.main.clone(),
        folded,
        fresh: fresh.to_vec(),
    };
    let range = pgl_range::verify(
        p,
        context.extended_key,
        &inputs,
        &state.range,
        &proof.range,
        transcript,
    )?;
    let cycles = state
        .cycles
        .checked_add(1)
        .ok_or(Error::ArithmeticOverflow)?;
    Ok(PendingAccumulator {
        state: PublicState {
            cycles,
            main,
            range,
        },
    })
}
