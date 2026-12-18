//! Small-modulus, non-constant-time reference primitives for ProtogaLattice v4.
//!
//! This crate contains no cryptographic random oracle or Fiat–Shamir transform.
//! Integer witnesses are never implicitly reduced before a norm check.
mod arithmetic;
mod polynomial;
mod protocol;
mod transcript;
pub use arithmetic::*;
pub use polynomial::*;
pub use protocol::*;
pub use transcript::*;

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidParameter(String),
    Dimension(String),
    InvalidProof(String),
    BoundExceeded(String),
    ArithmeticOverflow,
    Unsupported(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidParameter(s) => write!(f, "invalid parameter: {s}"),
            Self::Dimension(s) => write!(f, "invalid dimension: {s}"),
            Self::InvalidProof(s) => write!(f, "invalid proof: {s}"),
            Self::BoundExceeded(s) => write!(f, "bound exceeded: {s}"),
            Self::ArithmeticOverflow => write!(f, "integer arithmetic overflow"),
            Self::Unsupported(s) => write!(f, "unsupported: {s}"),
        }
    }
}
impl std::error::Error for Error {}
