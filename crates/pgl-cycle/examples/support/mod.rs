use pgl_core::{
    Challenge, CommitmentKey, MultiPoly, ProtocolParams, Result, RingContext, ScriptedTranscript,
    SparseRelation, Witness,
};
use pgl_cycle::Context;

pub struct Fixture {
    pub params: ProtocolParams,
    pub key: CommitmentKey,
    pub extended_key: CommitmentKey,
    pub relation: SparseRelation,
}

impl Fixture {
    pub fn new() -> Result<Self> {
        let ring = RingContext::new(97, 4)?;
        let params = ProtocolParams {
            ring,
            witness_width: 2,
            commitment_rank: 1,
            fold_arity: 1,
            boot_arity: 2,
            relation_degree: 2,
            fresh_bound: 1,
            main_bound: 6,
            folded_bound: 8,
            base: 3,
            challenge_l1_bound: 1,
            max_cycles: 2,
        };
        let ctx = &params.ring;
        let mut rows = Vec::new();
        for i in 0..params.witness_width {
            let x = MultiPoly::variable(ctx, params.witness_width, i)?;
            rows.push(x.mul(ctx, &x)?.sub(ctx, &x)?);
        }
        let relation = SparseRelation {
            width: params.witness_width,
            rows,
        };
        let layout = pgl_range::Layout::new(&params)?;
        // Public deterministic fixture matrix, not a cryptographic setup sampler.
        let mut row = Vec::new();
        for j in 0..layout.extended_width {
            row.push(ctx.from_integer(&[
                (3 * j + 1) as i128,
                (5 * j + 2) as i128,
                (7 * j + 3) as i128,
                (11 * j + 4) as i128,
            ])?);
        }
        let key = CommitmentKey {
            rows: vec![row[..params.witness_width].to_vec()],
        };
        let extended_key = CommitmentKey { rows: vec![row] };
        Ok(Self {
            params,
            key,
            extended_key,
            relation,
        })
    }

    pub fn context(&self) -> Context<'_, SparseRelation> {
        Context {
            params: &self.params,
            key: &self.key,
            extended_key: &self.extended_key,
            relation: &self.relation,
        }
    }

    pub fn fresh(&self, round: usize) -> Vec<Witness> {
        let mut witness = vec![vec![0; self.params.ring.n]; self.params.witness_width];
        witness[round % self.params.witness_width][0] = 1;
        vec![witness]
    }

    pub fn transcript(&self) -> Result<ScriptedTranscript> {
        let p = &self.params;
        let layout = pgl_range::Layout::new(p)?;
        let one = vec![1, 0, 0, 0];
        let minus_one = vec![-1, 0, 0, 0];
        let x = vec![0, 1, 0, 0];
        let mut tape = vec![
            Challenge::Small(x.clone()),
            Challenge::Small(minus_one.clone()),
        ];
        tape.extend((0..p.fold_arity).map(|_| Challenge::Small(x.clone())));
        tape.extend((0..p.boot_arity).map(|j| {
            Challenge::Small(if j % 2 == 0 {
                one.clone()
            } else {
                minus_one.clone()
            })
        }));
        tape.extend((0..layout.mu).map(|j| Challenge::Scalar((7 * j as u64 + 3) % p.ring.q)));
        tape.push(Challenge::Scalar(17));
        tape.extend((0..layout.mu).map(|j| Challenge::Scalar((11 * j as u64 + 5) % p.ring.q)));
        tape.extend(
            (0..p.fold_arity + 3)
                .map(|j| Challenge::Small(if j % 2 == 0 { one.clone() } else { x.clone() })),
        );
        tape.push(Challenge::Scalar(23));
        Ok(ScriptedTranscript::new(tape))
    }
}
