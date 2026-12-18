use crate::{Commitment, Error, Result, Ring, RingContext};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolParams {
    pub ring: RingContext,
    pub witness_width: usize,
    pub commitment_rank: usize,
    pub fold_arity: usize,
    pub boot_arity: usize,
    pub relation_degree: usize,
    pub fresh_bound: i128,
    pub main_bound: i128,
    pub folded_bound: i128,
    pub base: i128,
    pub challenge_l1_bound: i128,
    pub challenge_coefficient_bound: i128,
    pub max_cycles: u64,
}
fn mul(a: i128, b: i128) -> Result<i128> {
    a.checked_mul(b).ok_or(Error::ArithmeticOverflow)
}
fn add(a: i128, b: i128) -> Result<i128> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
fn as_int(a: usize) -> Result<i128> {
    i128::try_from(a).map_err(|_| Error::ArithmeticOverflow)
}
impl ProtocolParams {
    /// Figure 2 alone. Bootstrapping, range-proof and cycle fields are metadata
    /// here and do not restrict the standalone folding API.
    pub fn validate_fold(&self) -> Result<()> {
        RingContext::new(self.ring.q, self.ring.n)?;
        if self.witness_width == 0
            || self.commitment_rank == 0
            || self.fold_arity == 0
            || self.relation_degree < 2
            || self.fresh_bound < 0
            || self.main_bound < 0
            || self.challenge_l1_bound <= 0
            || self.challenge_coefficient_bound <= 0
        {
            return Err(Error::InvalidParameter(
                "invalid folding dimensions or bounds".into(),
            ));
        }
        let t = self.challenge_l1_bound;
        let fresh_coefficient = add(mul(add(mul(2, as_int(self.fold_arity)?)?, -1)?, t)?, 1)?;
        let required = add(
            mul(t, self.main_bound)?,
            mul(fresh_coefficient, self.fresh_bound)?,
        )?;
        if self.folded_bound < required || self.folded_bound > (self.ring.q as i128) / 2 {
            return Err(Error::InvalidParameter(
                "folded bound violates the honest norm recurrence or centered range".into(),
            ));
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        self.validate_fold()?;
        RingContext::new(self.ring.q, self.ring.n)?;
        if !self.witness_width.is_power_of_two()
            || self.commitment_rank == 0
            || self.fold_arity == 0
            || self.boot_arity < 2
            || self.relation_degree < 2
            || self.max_cycles == 0
        {
            return Err(Error::InvalidParameter(
                "invalid protocol dimensions, degree or horizon".into(),
            ));
        }
        if self.fresh_bound != 1 {
            return Err(Error::Unsupported(
                "base-field range proof requires fresh bound one".into(),
            ));
        }
        if self.main_bound <= 0
            || self.folded_bound <= self.main_bound
            || self.folded_bound > (self.ring.q as i128) / 2
            || self.base < 2
            || self.challenge_l1_bound <= 0
        {
            return Err(Error::InvalidParameter(
                "invalid witness, decomposition or challenge bounds".into(),
            ));
        }
        let t = self.challenge_l1_bound;
        let folded = add(
            mul(t, self.main_bound)?,
            add(mul(add(mul(2, as_int(self.fold_arity)?)?, -1)?, t)?, 1)?,
        )?;
        if folded > self.folded_bound {
            return Err(Error::InvalidParameter(
                "folded bound violates the honest norm recurrence".into(),
            ));
        }
        let boot = mul(
            mul(add(mul(2, as_int(self.boot_arity)?)?, -1)?, t)?,
            self.base - 1,
        )?;
        if boot > self.main_bound {
            return Err(Error::InvalidParameter(
                "main bound violates bootstrap norm recurrence".into(),
            ));
        }
        let exponent = u32::try_from(self.boot_arity).map_err(|_| Error::ArithmeticOverflow)?;
        let lower = (self.base - 1)
            .checked_pow(exponent)
            .ok_or(Error::ArithmeticOverflow)?;
        let upper = self
            .base
            .checked_pow(exponent)
            .ok_or(Error::ArithmeticOverflow)?;
        let target = add(self.folded_bound, 1)?;
        if lower >= target || upper < target {
            return Err(Error::InvalidParameter(
                "base is not the ceiling root of folded_bound + 1".into(),
            ));
        }
        mul(i128::from(self.max_cycles), self.delta()?)?;
        Ok(())
    }
    pub fn delta(&self) -> Result<i128> {
        if self.challenge_l1_bound < 0 || self.main_bound < 0 || self.folded_bound < 0 {
            return Err(Error::InvalidParameter("negative norm bound".into()));
        }
        mul(
            self.challenge_l1_bound,
            add(
                add(add(1, self.main_bound)?, self.folded_bound)?,
                as_int(self.fold_arity)?,
            )?,
        )
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainAccumulator {
    pub commitment: Commitment,
    pub beta: Vec<Ring>,
    pub error: Ring,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeAccumulator {
    pub commitment: Commitment,
    pub point: Vec<u128>,
    pub value: Ring,
}
