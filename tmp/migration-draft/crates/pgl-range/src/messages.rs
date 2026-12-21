//! Public statements, prover-only witness bundle, and ordered Figure 5 messages.
use pgl_core::{Commitment, MainAccumulator, Ring, Witness};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeInputs {
    pub incoming: MainAccumulator,
    pub folded: MainAccumulator,
    pub fresh: Vec<Commitment>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeWitnesses {
    pub incoming: Witness,
    pub folded: Witness,
    pub fresh: Vec<Witness>,
    pub side: Witness,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstMessage {
    pub digit_commitment: Commitment,
    pub digit_at_old: Ring,
    pub folded_at_old: Ring,
    /// Incoming main evaluation followed by the ordered fresh evaluations.
    pub inputs_at_old: Vec<Ring>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumcheckRound {
    pub coefficients: Vec<u128>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalMessage {
    pub side_at_new: Ring,
    pub digit_at_new: Ring,
    pub folded_at_new: Ring,
    pub inputs_at_new: Vec<Ring>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineMessage {
    pub coefficients: Vec<Ring>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeProof {
    pub first: FirstMessage,
    pub rounds: Vec<SumcheckRound>,
    pub terminal: TerminalMessage,
    pub line: LineMessage,
}
