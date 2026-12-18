//! Fold–Boot–Range coordination for the base-field ProtogaLattice v4 protocols.
//!
//! Verification returns a pending accumulator. No terminal opening verifier or
//! final argument is included. See the repository's Rust backbone documentation.
#![forbid(unsafe_code)]

mod context;
mod proof;
mod prover;
mod state;
mod verifier;

pub use context::Context;
pub use proof::CycleProof;
pub use prover::prove_cycle;
pub use state::{PendingAccumulator, PrivateState, PublicState};
pub use verifier::verify_cycle;
