use pgl_core::{MultiPoly, Ring};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldProof {
    /// Coefficients F_1,...,F_t; F_0 is the public incoming error.
    pub f_coefficients: Vec<Ring>,
    /// Quotients K_rs, in lexicographic (r,s) order with r <= s.
    pub quotients: Vec<MultiPoly>,
}
