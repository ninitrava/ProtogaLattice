use pgl_core::{MainAccumulator, RangeAccumulator, Witness};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicState {
    pub cycles: u64,
    pub main: MainAccumulator,
    pub range: RangeAccumulator,
}

/// Prover-only state. It is never passed to `verify_cycle`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateState {
    pub main: Witness,
    pub range: Witness,
}

/// Deferred statements produced by protocol verification, not final acceptance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingAccumulator {
    pub state: PublicState,
}
