//! Public statements, prover-only witness bundle, and ordered Figure 5 messages.
use pgl_core::{Commitment, MainAccumulator, Ring, Witness};

/// The two main states and ordered fresh commitments. Figure 5 checks
/// ranges. The underlying relation and the fold are checked separately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeInputs {
    pub incoming: MainAccumulator,
    pub folded: MainAccumulator,
    pub fresh: Vec<Commitment>,
}
/// Main and fresh vectors have width m. Only the side opening has width m-hat.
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
    pub folded_at_old: Option<Ring>,
    /// Incoming main evaluation followed by the ordered fresh evaluations.
    pub inputs_at_old: Vec<Ring>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumcheckRound {
    /// Constant coefficient first, at most five base-field elements.
    pub coefficients: Vec<u128>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalMessage {
    pub side_at_new: Ring,
    pub digit_at_new: Ring,
    pub folded_at_new: Option<Ring>,
    /// Incoming main evaluation followed by the ordered fresh evaluations.
    pub inputs_at_new: Vec<Ring>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineMessage {
    /// G in ascending powers, including the constant and linear terms.
    pub coefficients: Vec<Ring>,
}
/// Prover messages only. The verifier supplies its own challenges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeProof {
    pub first: FirstMessage,
    pub rounds: Vec<SumcheckRound>,
    pub terminal: TerminalMessage,
    pub line: LineMessage,
}

/// A borrowed range statement. The absence of a folded state selects the
/// standalone Fold relation of Definition 7. The verifier chooses the statement.
#[derive(Clone, Copy)]
pub struct BatchInputs<'a> {
    pub incoming: &'a MainAccumulator,
    pub folded: Option<&'a MainAccumulator>,
    pub fresh: &'a [Commitment],
}

impl<'a> From<&'a RangeInputs> for BatchInputs<'a> {
    fn from(inputs: &'a RangeInputs) -> Self {
        Self {
            incoming: &inputs.incoming,
            folded: Some(&inputs.folded),
            fresh: &inputs.fresh,
        }
    }
}

/// Openings must cover exactly the states of the public batch.
#[derive(Clone, Copy)]
pub struct BatchWitnesses<'a> {
    pub incoming: &'a Witness,
    pub folded: Option<&'a Witness>,
    pub fresh: &'a [Witness],
    pub side: &'a Witness,
}

impl<'a> From<&'a RangeWitnesses> for BatchWitnesses<'a> {
    fn from(w: &'a RangeWitnesses) -> Self {
        Self {
            incoming: &w.incoming,
            folded: Some(&w.folded),
            fresh: &w.fresh,
            side: &w.side,
        }
    }
}
