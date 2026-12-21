//! Reference implementation of Figure 2 of ProtogaLattice v4.
//!
//! Verification enforces immediate protocol checks and returns a pending
//! accumulator. It is not a terminal proof of the input relations.

mod common;
mod messages;
mod prover;
mod quotient;
mod verifier;

pub use common::{absorb_public, validate_commitment, validate_main_witness, validate_public};
pub use messages::FoldProof;
pub use prover::{prove, prove_profiled, ProverTimings};
pub use quotient::{
    affine_witness, divide_ideal, evaluate_quotients, quotient_count, validate_quotients,
};
pub use verifier::verify;

#[cfg(test)]
mod tests;
