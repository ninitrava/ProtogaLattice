use pgl_core::{Commitment, MultiPoly, Ring};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootProof {
    /// Full reference encoding, including the reconstructible index-zero values.
    pub digit_commitments: Vec<Commitment>,
    pub digit_evaluations: Vec<Ring>,
    pub quotients: Vec<MultiPoly>,
}
