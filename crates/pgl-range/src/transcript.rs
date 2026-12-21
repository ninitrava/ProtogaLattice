//! Interactive Figure 5 challenge source and public-context encoding.
use crate::{err, BatchInputs, Layout};
use pgl_core::{
    sampling::{uniform_scalar, BallSampler, RandomSource},
    *,
};

fn header(params: &ProtocolParams, domain: &[u8], include_folded: bool) -> Vec<u8> {
    let mut bytes = if include_folded {
        b"PGLv4/Figure5/base-field/u128-v1".to_vec()
    } else {
        b"PGLv4/FoldInputs/base-field/u128-v1".to_vec()
    };
    bytes.extend_from_slice(&(domain.len() as u64).to_le_bytes());
    bytes.extend_from_slice(domain);
    bytes.extend_from_slice(&params.ring.q.to_le_bytes());
    for v in [
        params.ring.n,
        params.witness_width,
        params.commitment_rank,
        params.fold_arity,
        params.boot_arity,
        params.relation_degree,
    ] {
        bytes.extend_from_slice(&(v as u64).to_le_bytes());
    }
    for v in [
        params.fresh_bound,
        params.main_bound,
        if include_folded {
            params.folded_bound
        } else {
            0
        },
        params.base,
        params.challenge_l1_bound,
        params.challenge_coefficient_bound,
    ] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes.extend_from_slice(&params.max_cycles.to_le_bytes());
    bytes
}

pub(crate) fn absorb_context(
    params: &ProtocolParams,
    key: &CommitmentKey,
    inputs: &BatchInputs<'_>,
    side: &RangeAccumulator,
    layout: &Layout,
    transcript: &mut impl Transcript,
) -> Result<()> {
    let mut bytes = header(
        params,
        &transcript.domain_descriptor(),
        layout.includes_folded(),
    );
    let (g0, g_mid) = layout.gadget_tables();
    bytes.extend(encode_scalars(&g0));
    if layout.includes_folded() {
        bytes.extend(encode_scalars(&g_mid));
    }
    for row in &key.rows {
        bytes.extend(encode_rings(row));
    }
    for main in std::iter::once(inputs.incoming).chain(inputs.folded) {
        bytes.extend(encode_rings(&main.commitment.0));
        bytes.extend(encode_rings(&main.beta));
        bytes.extend(encode_rings(std::slice::from_ref(&main.error)));
    }
    bytes.extend(encode_commitments(inputs.fresh));
    bytes.extend(encode_rings(&side.commitment.0));
    bytes.extend(encode_scalars(&side.point));
    bytes.extend(encode_rings(std::slice::from_ref(&side.value)));
    transcript.absorb("rp/context", &bytes)
}

pub(crate) fn scalar(
    ctx: &RingContext,
    transcript: &mut impl Transcript,
    label: &'static str,
) -> Result<u128> {
    let r = transcript.challenge_scalar(label)?;
    if r >= ctx.q {
        return Err(err("noncanonical base-field challenge"));
    }
    Ok(r)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Context,
    First,
    Tau(usize),
    Rho,
    Round(usize),
    Point(usize),
    Terminal,
    Chi(usize),
    Line,
    Alpha,
    Done,
}

/// In-process verifier oracle for one Figure 5 invocation. Use
/// `pgl_core::sampling::OsRandom` for fresh randomness. Replay uses the
/// recorded challenges and is intended for checking the same interaction.
pub struct RangeTranscript<R> {
    rng: R,
    ball: BallSampler,
    q: u128,
    mu: usize,
    count: usize,
    stage: Stage,
    domain: Vec<u8>,
    expected_header: Vec<u8>,
    tape: Vec<Challenge>,
    events: Vec<TranscriptEvent>,
}

impl<R: RandomSource> RangeTranscript<R> {
    pub fn new(params: &ProtocolParams, rng: R) -> Result<Self> {
        Self::with_layout(params, rng, Layout::new(params)?)
    }

    /// Challenge schedule for the input accumulator and fresh witnesses only.
    pub fn for_fold_inputs(params: &ProtocolParams, rng: R) -> Result<Self> {
        Self::with_layout(params, rng, Layout::for_fold_inputs(params)?)
    }

    fn with_layout(params: &ProtocolParams, rng: R, layout: Layout) -> Result<Self> {
        let ball = BallSampler::new(
            params.ring.n,
            params
                .challenge_coefficient_bound
                .try_into()
                .map_err(|_| Error::ArithmeticOverflow)?,
            params
                .challenge_l1_bound
                .try_into()
                .map_err(|_| Error::ArithmeticOverflow)?,
        )?;
        let mut domain = b"PGLv4/interactive/uniform-Zq/bounded-ball/v1".to_vec();
        domain.extend_from_slice(&ball.cardinality().to_le_bytes());
        Ok(Self {
            rng,
            ball,
            q: params.ring.q,
            mu: layout.mu,
            count: layout.challenge_count(params.fold_arity),
            stage: Stage::Context,
            expected_header: header(params, &domain, layout.includes_folded()),
            domain,
            tape: Vec::new(),
            events: Vec::new(),
        })
    }

    pub fn complete(&self) -> bool {
        self.stage == Stage::Done
    }
    pub fn events(&self) -> &[TranscriptEvent] {
        &self.events
    }
    pub fn challenges(&self) -> &[Challenge] {
        &self.tape
    }
    pub fn replay(&self) -> Result<ScriptedTranscript> {
        if !self.complete() {
            return Err(err("incomplete Figure 5 transcript"));
        }
        Ok(ScriptedTranscript::with_domain(
            self.tape.clone(),
            self.domain.clone(),
        ))
    }
    fn issue(&mut self, label: &'static str, challenge: Challenge, next: Stage) {
        self.events
            .push(TranscriptEvent::challenge(label, &challenge));
        self.tape.push(challenge);
        self.stage = next;
    }
}

impl<R: RandomSource> Transcript for RangeTranscript<R> {
    fn domain_descriptor(&self) -> Vec<u8> {
        self.domain.clone()
    }
    fn absorb(&mut self, label: &'static str, data: &[u8]) -> Result<()> {
        self.stage = match (self.stage, label) {
            (Stage::Context, "rp/context") if data.starts_with(&self.expected_header) => {
                Stage::First
            }
            (Stage::First, "rp/first") if self.mu == 0 => Stage::Rho,
            (Stage::First, "rp/first") => Stage::Tau(0),
            (Stage::Round(i), "rp/sumcheck") => Stage::Point(i),
            (Stage::Terminal, "rp/terminal") => Stage::Chi(0),
            (Stage::Line, "rp/line") => Stage::Alpha,
            _ => return Err(err("unexpected Figure 5 context or message order")),
        };
        self.events.push(TranscriptEvent::message(label, data));
        Ok(())
    }
    fn challenge_ring(&mut self, _: &'static str) -> Result<Ring> {
        Err(err("Figure 5 has no CRT field challenge"))
    }
    fn challenge_scalar(&mut self, label: &'static str) -> Result<u128> {
        let next = match (self.stage, label) {
            (Stage::Tau(i), "rp/tau") if i + 1 == self.mu => Stage::Rho,
            (Stage::Tau(i), "rp/tau") => Stage::Tau(i + 1),
            (Stage::Rho, "rp/rho") if self.mu == 0 => Stage::Terminal,
            (Stage::Rho, "rp/rho") => Stage::Round(0),
            (Stage::Point(i), "rp/sc-challenge") if i + 1 == self.mu => Stage::Terminal,
            (Stage::Point(i), "rp/sc-challenge") => Stage::Round(i + 1),
            (Stage::Alpha, "rp/line-challenge") => Stage::Done,
            _ => return Err(err("unexpected Figure 5 scalar challenge order")),
        };
        let value = uniform_scalar(&mut self.rng, self.q)?;
        self.issue(label, Challenge::Scalar(value), next);
        Ok(value)
    }
    fn challenge_small(&mut self, label: &'static str) -> Result<SmallChallenge> {
        let next = match (self.stage, label) {
            (Stage::Chi(i), "rp/chi") if i + 1 == self.count => Stage::Line,
            (Stage::Chi(i), "rp/chi") => Stage::Chi(i + 1),
            _ => return Err(err("unexpected Figure 5 folding challenge order")),
        };
        let value = self.ball.sample(&mut self.rng)?;
        self.issue(label, Challenge::Small(value.clone()), next);
        Ok(value)
    }
}
