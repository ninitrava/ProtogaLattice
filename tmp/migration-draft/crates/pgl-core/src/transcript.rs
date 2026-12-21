use crate::{Commitment, Error, MultiPoly, Result, Ring, SmallChallenge};

pub trait Transcript {
    fn absorb(&mut self, label: &'static str, data: &[u8]) -> Result<()>;
    fn challenge_small(&mut self, label: &'static str) -> Result<SmallChallenge>;
    fn challenge_scalar(&mut self, label: &'static str) -> Result<u128>;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Challenge {
    Small(SmallChallenge),
    Scalar(u128),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscriptEvent {
    pub label: &'static str,
    pub data: Vec<u8>,
}
/// Deterministic interactive challenge tape for tests. This is not Fiat–Shamir.
/// The event log contains a type tag and explicit label/data length framing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptedTranscript {
    tape: Vec<Challenge>,
    position: usize,
    events: Vec<TranscriptEvent>,
}
impl ScriptedTranscript {
    pub fn new(tape: Vec<Challenge>) -> Self {
        Self {
            tape,
            position: 0,
            events: Vec::new(),
        }
    }
    pub fn events(&self) -> &[TranscriptEvent] {
        &self.events
    }
    pub fn remaining(&self) -> usize {
        self.tape.len() - self.position
    }
    fn record(&mut self, tag: u8, label: &'static str, data: &[u8]) {
        let mut frame = vec![tag];
        put_len(&mut frame, label.len());
        frame.extend_from_slice(label.as_bytes());
        put_len(&mut frame, data.len());
        frame.extend_from_slice(data);
        self.events.push(TranscriptEvent { label, data: frame });
    }
}
impl Transcript for ScriptedTranscript {
    fn absorb(&mut self, label: &'static str, data: &[u8]) -> Result<()> {
        self.record(0, label, data);
        Ok(())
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
        let mut bytes = Vec::new();
        put_len(&mut bytes, value.len());
        for &x in &value {
            bytes.extend_from_slice(&x.to_le_bytes());
        }
        self.position += 1;
        self.record(1, label, &bytes);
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
        self.position += 1;
        self.record(2, label, &value.to_le_bytes());
        Ok(value)
    }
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
