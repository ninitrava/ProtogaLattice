use crate::{Context, CycleProof, PendingAccumulator, PrivateState, PublicState};
use pgl_core::{
    embed_witness, mle_ring, witness_norm, Commitment, Error, Relation, Result, Transcript, Witness,
};

/// Compute one complete cycle without mutating the caller's prior state.
pub fn prove_cycle<R: Relation, T: Transcript>(
    context: &Context<'_, R>,
    state: &PublicState,
    private: &PrivateState,
    fresh: &[Commitment],
    fresh_witnesses: &[Witness],
    transcript: &mut T,
) -> Result<(CycleProof, PendingAccumulator, PrivateState)> {
    context.validate_state(state, fresh)?;
    let p = context.params;
    let ctx = &p.ring;
    let side_bound = p
        .delta()?
        .checked_mul(i128::from(state.cycles))
        .ok_or(Error::ArithmeticOverflow)?;
    if witness_norm(&private.range)? > side_bound {
        return Err(Error::BoundExceeded("incoming side witness".into()));
    }
    if context.extended_key.commit(ctx, &private.range)? != state.range.commitment
        || mle_ring(
            ctx,
            &embed_witness(ctx, &private.range)?,
            &state.range.point,
        )? != state.range.value
    {
        return Err(Error::InvalidProof(
            "inconsistent incoming side witness".into(),
        ));
    }
    context.bind(state, fresh, transcript)?;
    let (fold, folded, folded_witness) = pgl_fold::prove(
        p,
        context.key,
        context.relation,
        &state.main,
        &private.main,
        fresh,
        fresh_witnesses,
        transcript,
    )?;
    let (boot, main, main_witness) = pgl_boot::prove(
        p,
        context.key,
        context.relation,
        &folded,
        &folded_witness,
        transcript,
    )?;
    let inputs = pgl_range::RangeInputs {
        incoming: state.main.clone(),
        folded,
        fresh: fresh.to_vec(),
    };
    let witnesses = pgl_range::RangeWitnesses {
        incoming: private.main.clone(),
        folded: folded_witness,
        fresh: fresh_witnesses.to_vec(),
        side: private.range.clone(),
    };
    let (range_proof, range, range_witness) = pgl_range::prove(
        p,
        context.extended_key,
        &inputs,
        &state.range,
        &witnesses,
        transcript,
    )?;
    let cycles = state
        .cycles
        .checked_add(1)
        .ok_or(Error::ArithmeticOverflow)?;
    let next_bound = p
        .delta()?
        .checked_mul(i128::from(cycles))
        .ok_or(Error::ArithmeticOverflow)?;
    if witness_norm(&range_witness)? > next_bound {
        return Err(Error::BoundExceeded("outgoing side witness".into()));
    }
    Ok((
        CycleProof {
            fold,
            boot,
            range: range_proof,
        },
        PendingAccumulator {
            state: PublicState {
                cycles,
                main,
                range,
            },
        },
        PrivateState {
            main: main_witness,
            range: range_witness,
        },
    ))
}
