use pgl_boot::BootProof;
use pgl_fold::FoldProof;
use pgl_range::RangeProof;

/// Messages only. No secret witness or prover acceptance flag is included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CycleProof {
    pub fold: FoldProof,
    pub boot: BootProof,
    pub range: RangeProof,
}
