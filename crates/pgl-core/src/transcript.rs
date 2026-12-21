use crate::{Commitment, Error, MultiPoly, Result, Ring, SmallChallenge};

/// Scalar encodings use 16 little-endian bytes; structural lengths use 8.
pub trait Transcript {
    /// Canonical description of the challenge domains and their encoding.
    fn domain_descriptor(&self) -> Vec<u8> {
        b"PGLv4/unrestricted-test-transcript/v1".to_vec()
    }
    fn absorb(&mut self, label: &'static str, data: &[u8]) -> Result<()>;
    /// Rerandomization challenges: the configured source must sample the
    /// designated CRT-embedded field. They do not multiply integer witnesses.
    fn challenge_ring(&mut self, label: &'static str) -> Result<Ring>;
    fn challenge_small(&mut self, label: &'static str) -> Result<SmallChallenge>;
    fn challenge_scalar(&mut self, label: &'static str) -> Result<u128>;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Challenge {
    Ring(Ring),
    Small(SmallChallenge),
    Scalar(u128),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscriptEvent {
    pub label: &'static str,
    pub data: Vec<u8>,
}
impl TranscriptEvent {
    pub fn message(label: &'static str, data: &[u8]) -> Self {
        frame_event(0, label, data)
    }

    pub fn challenge(label: &'static str, challenge: &Challenge) -> Self {
        match challenge {
            Challenge::Small(value) => {
                let mut bytes = Vec::new();
                put_len(&mut bytes, value.len());
                for x in value {
                    bytes.extend_from_slice(&x.to_le_bytes());
                }
                frame_event(1, label, &bytes)
            }
            Challenge::Scalar(value) => frame_event(2, label, &value.to_le_bytes()),
            Challenge::Ring(value) => {
                frame_event(3, label, &encode_rings(std::slice::from_ref(value)))
            }
        }
    }
}
/// Deterministic interactive challenge tape for tests. This is not Fiat–Shamir.
/// The event log contains a type tag and explicit label/data length framing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptedTranscript {
    domain: Vec<u8>,
    tape: Vec<Challenge>,
    position: usize,
    events: Vec<TranscriptEvent>,
}
impl ScriptedTranscript {
    pub fn new(tape: Vec<Challenge>) -> Self {
        Self {
            domain: b"PGLv4/unrestricted-test-transcript/v1".to_vec(),
            tape,
            position: 0,
            events: Vec::new(),
        }
    }
    pub fn with_domain(tape: Vec<Challenge>, domain: Vec<u8>) -> Self {
        Self {
            domain,
            ..Self::new(tape)
        }
    }
    pub fn events(&self) -> &[TranscriptEvent] {
        &self.events
    }
    pub fn remaining(&self) -> usize {
        self.tape.len() - self.position
    }
    fn record_challenge(&mut self, label: &'static str) {
        self.events
            .push(TranscriptEvent::challenge(label, &self.tape[self.position]));
        self.position += 1;
    }
}
impl Transcript for ScriptedTranscript {
    fn domain_descriptor(&self) -> Vec<u8> {
        self.domain.clone()
    }
    fn absorb(&mut self, label: &'static str, data: &[u8]) -> Result<()> {
        self.events.push(TranscriptEvent::message(label, data));
        Ok(())
    }
    fn challenge_ring(&mut self, label: &'static str) -> Result<Ring> {
        let value = match self.tape.get(self.position) {
            Some(Challenge::Ring(v)) => v.clone(),
            Some(_) => {
                return Err(Error::InvalidProof(
                    "expected ring challenge on test tape".into(),
                ))
            }
            None => return Err(Error::InvalidProof("test challenge tape exhausted".into())),
        };
        self.record_challenge(label);
        Ok(value)
    }
    fn challenge_small(&mut self, label: &'static str) -> Result<SmallChallenge> {
        let value = match self.tape.get(self.position) {
            Some(Challenge::Small(v)) => v.clone(),
            Some(_) => {
                return Err(Error::InvalidProof(
                    "expected small challenge on test tape".into(),
                ))
            }
            None => return Err(Error::InvalidProof("test challenge tape exhausted".into())),
        };
        self.record_challenge(label);
        Ok(value)
    }
    fn challenge_scalar(&mut self, label: &'static str) -> Result<u128> {
        let value = match self.tape.get(self.position) {
            Some(Challenge::Scalar(v)) => *v,
            Some(_) => {
                return Err(Error::InvalidProof(
                    "expected scalar challenge on test tape".into(),
                ))
            }
            None => return Err(Error::InvalidProof("test challenge tape exhausted".into())),
        };
        self.record_challenge(label);
        Ok(value)
    }
}
fn frame_event(tag: u8, label: &'static str, data: &[u8]) -> TranscriptEvent {
    let mut frame = vec![tag];
    put_len(&mut frame, label.len());
    frame.extend_from_slice(label.as_bytes());
    put_len(&mut frame, data.len());
    frame.extend_from_slice(data);
    TranscriptEvent { label, data: frame }
}
fn put_len(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_le_bytes());
}
pub fn encode_scalars(values: &[u128]) -> Vec<u8> {
    let mut out = Vec::new();
    put_len(&mut out, values.len());
    for x in values {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out
}
pub fn encode_rings(values: &[Ring]) -> Vec<u8> {
    let mut out = Vec::new();
    put_len(&mut out, values.len());
    for r in values {
        out.extend(encode_scalars(&r.0));
    }
    out
}
pub fn encode_commitments(values: &[Commitment]) -> Vec<u8> {
    let mut out = Vec::new();
    put_len(&mut out, values.len());
    for c in values {
        out.extend(encode_rings(&c.0));
    }
    out
}
pub fn encode_polynomials(values: &[MultiPoly]) -> Vec<u8> {
    let mut out = Vec::new();
    put_len(&mut out, values.len());
    for p in values {
        put_len(&mut out, p.variables);
        put_len(&mut out, p.terms.len());
        let mut terms = p.terms.iter().collect::<Vec<_>>();
        // Total degree then lexicographic exponent vector, as in the specification.
        terms.sort_by(|(a, _), (b, _)| {
            a.iter()
                .fold(0usize, |x, &y| x.saturating_add(y))
                .cmp(&b.iter().fold(0usize, |x, &y| x.saturating_add(y)))
                .then(a.cmp(b))
        });
        for (powers, coefficient) in terms {
            put_len(&mut out, powers.len());
            for &e in powers {
                out.extend_from_slice(&(e as u64).to_le_bytes());
            }
            out.extend(encode_scalars(&coefficient.0));
        }
    }
    out
}
