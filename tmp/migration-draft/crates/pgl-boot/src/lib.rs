//! Reference implementation of the relaxed witness bootstrap in Figure 3.
//! The returned main accumulator remains a deferred relation.

mod common;
mod messages;
mod prover;
mod verifier;

pub use common::decompose;
pub use messages::BootProof;
pub use prover::prove;
pub use verifier::verify;

#[cfg(test)]
mod tests;
