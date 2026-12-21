//! Derived exact-sum gadget dimensions and padded block layout.
use crate::{err, ternary_gadget, MAX_COEFFICIENTS};
use pgl_core::{Error, ProtocolParams, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub gadget_incoming: Vec<u64>,
    pub gadget_folded: Vec<u64>,
    pub blocks: usize,
    pub h: usize,
    pub extended_width: usize,
    pub ell_hat: usize,
    pub mu: usize,
}
impl Layout {
    pub fn new(params: &ProtocolParams) -> Result<Self> {
        params.validate()?;
        if params.fresh_bound != 1 {
            return Err(Error::Unsupported(
                "RP reference requires ternary fresh inputs".into(),
            ));
        }
        if params.ring.q < 5 {
            return Err(Error::Unsupported(
                "degree-four sumcheck needs q >= 5".into(),
            ));
        }
        if !params.witness_width.is_power_of_two() {
            return Err(err("main width must be a power of two"));
        }
        let b0 = u64::try_from(params.main_bound).map_err(|_| err("invalid incoming bound"))?;
        let b1 = u64::try_from(params.folded_bound).map_err(|_| err("invalid folded bound"))?;
        let gadget_incoming = ternary_gadget(b0)?;
        let gadget_folded = ternary_gadget(b1)?;
        let count = gadget_incoming
            .len()
            .checked_add(gadget_folded.len())
            .ok_or(Error::ArithmeticOverflow)?;
        let blocks = count
            .max(1)
            .checked_next_power_of_two()
            .ok_or(Error::ArithmeticOverflow)?;
        let extended_width = blocks
            .checked_mul(params.witness_width)
            .ok_or(Error::ArithmeticOverflow)?;
        let size = extended_width
            .checked_mul(params.ring.n)
            .ok_or(Error::ArithmeticOverflow)?;
        if size > MAX_COEFFICIENTS {
            return Err(Error::Unsupported(format!(
                "RP brute-force reference supports at most {MAX_COEFFICIENTS} coefficient entries"
            )));
        }
        Ok(Self {
            gadget_incoming,
            gadget_folded,
            blocks,
            h: blocks.trailing_zeros() as usize,
            extended_width,
            ell_hat: extended_width.trailing_zeros() as usize,
            mu: size.trailing_zeros() as usize,
        })
    }
    pub(crate) fn gadget_tables(&self) -> (Vec<u128>, Vec<u128>) {
        let mut a = vec![0; self.blocks];
        let mut b = a.clone();
        a[..self.gadget_incoming.len()].copy_from_slice(&self.gadget_incoming);
        let start = self.gadget_incoming.len();
        b[start..start + self.gadget_folded.len()].copy_from_slice(&self.gadget_folded);
        (a, b)
    }
}
