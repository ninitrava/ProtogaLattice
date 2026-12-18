use crate::{PrivateState, PublicState};
use pgl_core::{
    encode_commitments, encode_rings, encode_scalars, Commitment, CommitmentKey, Error,
    MainAccumulator, ProtocolParams, RangeAccumulator, Relation, Result, Transcript,
};

/// Immutable protocol context; the reference binds its full public encoding.
pub struct Context<'a, R: Relation> {
    pub params: &'a ProtocolParams,
    pub key: &'a CommitmentKey,
    pub extended_key: &'a CommitmentKey,
    pub relation: &'a R,
}

impl<R: Relation> Context<'_, R> {
    pub fn validate(&self) -> Result<()> {
        self.params.validate()?;
        let ctx = &self.params.ring;
        self.key.validate(ctx)?;
        self.extended_key.validate(ctx)?;
        self.extended_key.ensure_prefix(self.key)?;
        let layout = pgl_range::Layout::new(self.params)?;
        if self.key.width() != self.params.witness_width
            || self.key.rank() != self.params.commitment_rank
            || self.extended_key.width() != layout.extended_width
            || self.extended_key.rank() != self.params.commitment_rank
            || self.relation.witness_width() != self.params.witness_width
            || self.relation.row_count() == 0
            || self.relation.degree() > self.params.relation_degree
        {
            return Err(Error::Dimension("cycle context dimensions".into()));
        }
        let zero = vec![ctx.zero(); self.params.witness_width];
        let rows = self.relation.evaluate(ctx, &zero)?;
        if rows.len() != self.relation.row_count() || rows.iter().any(|r| r != &ctx.zero()) {
            return Err(Error::InvalidParameter(
                "relation must satisfy f(0)=0".into(),
            ));
        }
        Ok(())
    }

    pub fn initialize(&self) -> Result<(PublicState, PrivateState)> {
        self.validate()?;
        let p = self.params;
        let ctx = &p.ring;
        let layout = pgl_range::Layout::new(p)?;
        let main = vec![vec![0; ctx.n]; p.witness_width];
        let range = vec![vec![0; ctx.n]; layout.extended_width];
        let beta_len = self
            .relation
            .row_count()
            .next_power_of_two()
            .trailing_zeros() as usize;
        let public = PublicState {
            cycles: 0,
            main: MainAccumulator {
                commitment: self.key.commit(ctx, &main)?,
                beta: vec![ctx.zero(); beta_len],
                error: ctx.zero(),
            },
            range: RangeAccumulator {
                commitment: self.extended_key.commit(ctx, &range)?,
                point: vec![0; layout.ell_hat],
                value: ctx.zero(),
            },
        };
        Ok((public, PrivateState { main, range }))
    }

    pub(crate) fn validate_state(&self, state: &PublicState, fresh: &[Commitment]) -> Result<()> {
        self.validate()?;
        let ctx = &self.params.ring;
        let layout = pgl_range::Layout::new(self.params)?;
        let beta_len = self
            .relation
            .row_count()
            .next_power_of_two()
            .trailing_zeros() as usize;
        if state.cycles >= self.params.max_cycles {
            return Err(Error::BoundExceeded(
                "configured folding horizon exhausted".into(),
            ));
        }
        if fresh.len() != self.params.fold_arity
            || state.main.beta.len() != beta_len
            || state.range.point.len() != layout.ell_hat
        {
            return Err(Error::Dimension("cycle public state dimensions".into()));
        }
        for commitment in std::iter::once(&state.main.commitment)
            .chain(std::iter::once(&state.range.commitment))
            .chain(fresh)
        {
            if commitment.0.len() != self.params.commitment_rank {
                return Err(Error::Dimension("commitment rank".into()));
            }
            for value in &commitment.0 {
                ctx.validate(value)?;
            }
        }
        for beta in &state.main.beta {
            ctx.validate(beta)?;
        }
        ctx.validate(&state.main.error)?;
        ctx.validate(&state.range.value)?;
        if state.range.point.iter().any(|x| *x >= ctx.q) {
            return Err(Error::InvalidProof(
                "noncanonical side evaluation point".into(),
            ));
        }
        if state.cycles == 0 && state != &self.initialize()?.0 {
            return Err(Error::InvalidProof(
                "incorrect zero-cycle initialization".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn bind<T: Transcript>(
        &self,
        state: &PublicState,
        fresh: &[Commitment],
        transcript: &mut T,
    ) -> Result<()> {
        let p = self.params;
        transcript.absorb("pgl/version", b"pgl-v4-base-field-reference-v1")?;
        let mut parameters = encode_scalars(&[
            p.ring.q,
            p.ring.n as u64,
            p.witness_width as u64,
            p.commitment_rank as u64,
            p.fold_arity as u64,
            p.boot_arity as u64,
            p.relation_degree as u64,
            p.max_cycles,
        ]);
        for value in [
            p.fresh_bound,
            p.main_bound,
            p.folded_bound,
            p.base,
            p.challenge_l1_bound,
        ] {
            parameters.extend_from_slice(&value.to_le_bytes());
        }
        transcript.absorb("pgl/parameters", &parameters)?;
        transcript.absorb("pgl/relation", &self.relation.descriptor(&p.ring)?)?;
        let main_rows: Vec<_> = self.key.rows.iter().cloned().map(Commitment).collect();
        let extended_rows: Vec<_> = self
            .extended_key
            .rows
            .iter()
            .cloned()
            .map(Commitment)
            .collect();
        transcript.absorb("pgl/key", &encode_commitments(&main_rows))?;
        transcript.absorb("pgl/extended-key", &encode_commitments(&extended_rows))?;
        transcript.absorb("pgl/cycle", &state.cycles.to_le_bytes())?;
        transcript.absorb(
            "pgl/main-commitment",
            &encode_rings(&state.main.commitment.0),
        )?;
        transcript.absorb("pgl/beta", &encode_rings(&state.main.beta))?;
        transcript.absorb(
            "pgl/error",
            &encode_rings(std::slice::from_ref(&state.main.error)),
        )?;
        transcript.absorb(
            "pgl/range-commitment",
            &encode_rings(&state.range.commitment.0),
        )?;
        transcript.absorb("pgl/range-point", &encode_scalars(&state.range.point))?;
        transcript.absorb(
            "pgl/range-value",
            &encode_rings(std::slice::from_ref(&state.range.value)),
        )?;
        transcript.absorb("pgl/fresh", &encode_commitments(fresh))?;
        Ok(())
    }
}
