use crate::{Error, Result};

pub type IntegerPolynomial = Vec<i128>;
pub type Witness = Vec<IntegerPolynomial>;
pub type SmallChallenge = IntegerPolynomial;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring(pub Vec<u128>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingContext {
    pub q: u128,
    pub n: usize,
}
impl RingContext {
    pub fn new(q: u128, n: usize) -> Result<Self> {
        if q < 3 || q > (1u128 << 31) || q % 2 == 0 || !n.is_power_of_two() {
            return Err(Error::InvalidParameter(
                "expected odd prime q < 2^31 and power-of-two N".into(),
            ));
        }
        let mut d = 3;
        while d * d <= q {
            if q % d == 0 {
                return Err(Error::InvalidParameter("modulus is not prime".into()));
            }
            d += 2;
        }
        Ok(Self { q, n })
    }
    pub fn validate(&self, a: &Ring) -> Result<()> {
        if self.q < 3 || self.q > (1u128 << 31) || self.q % 2 == 0 || !self.n.is_power_of_two() {
            return Err(Error::InvalidParameter(
                "invalid reference ring context".into(),
            ));
        }
        if a.0.len() != self.n {
            return Err(Error::Dimension("ring coefficient count".into()));
        }
        if a.0.iter().any(|&v| v >= self.q) {
            return Err(Error::InvalidProof("noncanonical ring coefficient".into()));
        }
        Ok(())
    }
    pub fn zero(&self) -> Ring {
        Ring(vec![0; self.n])
    }
    pub fn one(&self) -> Ring {
        self.constant(1)
    }
    pub fn constant(&self, a: i128) -> Ring {
        let mut v = vec![0; self.n];
        if self.n > 0 {
            v[0] = a.rem_euclid((self.q as i128)) as u128;
        }
        Ring(v)
    }
    pub fn from_integer(&self, a: &[i128]) -> Result<Ring> {
        if a.len() != self.n {
            return Err(Error::Dimension(
                "integer polynomial coefficient count".into(),
            ));
        }
        if self.q < 3 {
            return Err(Error::InvalidParameter("invalid modulus".into()));
        }
        let r = Ring(
            a.iter()
                .map(|&x| x.rem_euclid((self.q as i128)) as u128)
                .collect(),
        );
        self.validate(&r)?;
        Ok(r)
    }
    pub fn centered(&self, a: &Ring) -> Result<IntegerPolynomial> {
        self.validate(a)?;
        Ok(a.0
            .iter()
            .map(|&x| {
                if x > self.q / 2 {
                    (x as i128) - (self.q as i128)
                } else {
                    (x as i128)
                }
            })
            .collect())
    }
    pub fn fadd(&self, a: u128, b: u128) -> u128 {
        ((u128::from(a) + u128::from(b)) % u128::from(self.q)) as u128
    }
    pub fn fsub(&self, a: u128, b: u128) -> u128 {
        ((u128::from(a % self.q) + u128::from(self.q) - u128::from(b % self.q))
            % u128::from(self.q)) as u128
    }
    pub fn fmul(&self, a: u128, b: u128) -> u128 {
        ((u128::from(a) * u128::from(b)) % u128::from(self.q)) as u128
    }
    pub fn fpow(&self, mut a: u128, mut exponent: usize) -> u128 {
        let mut out = 1;
        while exponent > 0 {
            if exponent & 1 == 1 {
                out = self.fmul(out, a);
            }
            exponent >>= 1;
            if exponent > 0 {
                a = self.fmul(a, a);
            }
        }
        out
    }
    pub fn finv(&self, a: u128) -> Result<u128> {
        if a == 0 || a >= self.q {
            return Err(Error::InvalidParameter(
                "inverse requires a canonical nonzero scalar".into(),
            ));
        }
        let inverse = self.fpow(a, (self.q - 2) as usize);
        if self.fmul(a, inverse) != 1 {
            return Err(Error::InvalidParameter("scalar is not invertible".into()));
        }
        Ok(inverse)
    }
    pub fn add(&self, a: &Ring, b: &Ring) -> Result<Ring> {
        self.validate(a)?;
        self.validate(b)?;
        Ok(Ring(
            a.0.iter()
                .zip(&b.0)
                .map(|(&x, &y)| self.fadd(x, y))
                .collect(),
        ))
    }
    pub fn sub(&self, a: &Ring, b: &Ring) -> Result<Ring> {
        self.validate(a)?;
        self.validate(b)?;
        Ok(Ring(
            a.0.iter()
                .zip(&b.0)
                .map(|(&x, &y)| self.fsub(x, y))
                .collect(),
        ))
    }
    pub fn scale(&self, a: &Ring, b: u128) -> Result<Ring> {
        self.validate(a)?;
        if b >= self.q {
            return Err(Error::InvalidProof("noncanonical scalar".into()));
        }
        Ok(Ring(a.0.iter().map(|&x| self.fmul(x, b)).collect()))
    }
    pub fn mul(&self, a: &Ring, b: &Ring) -> Result<Ring> {
        self.validate(a)?;
        self.validate(b)?;
        let mut c = vec![0; self.n];
        for (i, &x) in a.0.iter().enumerate() {
            for (j, &y) in b.0.iter().enumerate() {
                let z = self.fmul(x, y);
                let index = i.checked_add(j).ok_or(Error::ArithmeticOverflow)?;
                if index < self.n {
                    c[index] = self.fadd(c[index], z);
                } else {
                    c[index - self.n] = self.fsub(c[index - self.n], z);
                }
            }
        }
        Ok(Ring(c))
    }
    pub fn pow(&self, a: &Ring, mut exponent: usize) -> Result<Ring> {
        self.validate(a)?;
        let mut out = self.one();
        let mut base = a.clone();
        while exponent > 0 {
            if exponent & 1 == 1 {
                out = self.mul(&out, &base)?;
            }
            exponent >>= 1;
            if exponent > 0 {
                base = self.mul(&base, &base)?;
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commitment(pub Vec<Ring>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitmentKey {
    pub rows: Vec<Vec<Ring>>,
}
impl CommitmentKey {
    pub fn width(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }
    pub fn rank(&self) -> usize {
        self.rows.len()
    }
    pub fn validate(&self, ctx: &RingContext) -> Result<()> {
        if self.rank() == 0 || self.width() == 0 {
            return Err(Error::Dimension("empty commitment key".into()));
        }
        for row in &self.rows {
            if row.len() != self.width() {
                return Err(Error::Dimension("ragged commitment key".into()));
            }
            for a in row {
                ctx.validate(a)?;
            }
        }
        Ok(())
    }
    pub fn commit(&self, ctx: &RingContext, w: &Witness) -> Result<Commitment> {
        self.validate(ctx)?;
        if w.len() != self.width() {
            return Err(Error::Dimension("commitment witness width".into()));
        }
        let v = embed_witness(ctx, w)?;
        let mut output = Vec::with_capacity(self.rank());
        for row in &self.rows {
            let mut sum = ctx.zero();
            for (a, x) in row.iter().zip(&v) {
                sum = ctx.add(&sum, &ctx.mul(a, x)?)?;
            }
            output.push(sum);
        }
        Ok(Commitment(output))
    }
    /// Check that `self` is an extension with exactly the supplied key as prefix.
    pub fn ensure_prefix(&self, base: &CommitmentKey) -> Result<()> {
        if self.rank() == 0
            || base.rank() == 0
            || self.rank() != base.rank()
            || base.width() == 0
            || self.width() < base.width()
        {
            return Err(Error::Dimension("commitment key prefix dimensions".into()));
        }
        for (row, b) in self.rows.iter().zip(&base.rows) {
            if row.len() != self.width() || b.len() != base.width() {
                return Err(Error::Dimension("ragged commitment key".into()));
            }
            if &row[..base.width()] != b.as_slice() {
                return Err(Error::InvalidParameter(
                    "extension commitment key prefix differs".into(),
                ));
            }
        }
        Ok(())
    }
}
pub fn combine_commitments(
    ctx: &RingContext,
    coefficients: &[Ring],
    commitments: &[Commitment],
) -> Result<Commitment> {
    if coefficients.len() != commitments.len() || commitments.is_empty() {
        return Err(Error::Dimension("commitment combination count".into()));
    }
    let rank = commitments[0].0.len();
    if rank == 0 {
        return Err(Error::Dimension("zero commitment rank".into()));
    }
    let mut out = vec![ctx.zero(); rank];
    for (c, t) in coefficients.iter().zip(commitments) {
        ctx.validate(c)?;
        if t.0.len() != rank {
            return Err(Error::Dimension("commitment rank".into()));
        }
        for (o, v) in out.iter_mut().zip(&t.0) {
            *o = ctx.add(o, &ctx.mul(c, v)?)?;
        }
    }
    Ok(Commitment(out))
}
pub fn embed_witness(ctx: &RingContext, w: &Witness) -> Result<Vec<Ring>> {
    w.iter().map(|p| ctx.from_integer(p)).collect()
}
pub fn witness_norm(w: &Witness) -> Result<i128> {
    let mut n = 0;
    for p in w {
        for &a in p {
            n = n.max(a.checked_abs().ok_or(Error::ArithmeticOverflow)?);
        }
    }
    Ok(n)
}
pub fn pad_witness(ctx: &RingContext, w: &Witness, width: usize) -> Result<Witness> {
    if w.len() > width {
        return Err(Error::Dimension("padding would truncate witness".into()));
    }
    if w.iter().any(|p| p.len() != ctx.n) {
        return Err(Error::Dimension("witness polynomial size".into()));
    }
    let mut out = w.clone();
    out.resize(width, vec![0; ctx.n]);
    Ok(out)
}
/// Exact signed negacyclic multiplication. No modular reduction is performed.
pub fn integer_mul(ctx: &RingContext, a: &[i128], b: &[i128]) -> Result<IntegerPolynomial> {
    if a.len() != ctx.n || b.len() != ctx.n {
        return Err(Error::Dimension("integer product coefficient count".into()));
    }
    let mut out = vec![0i128; ctx.n];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let product = x.checked_mul(y).ok_or(Error::ArithmeticOverflow)?;
            let index = i.checked_add(j).ok_or(Error::ArithmeticOverflow)?;
            if index < ctx.n {
                out[index] = out[index]
                    .checked_add(product)
                    .ok_or(Error::ArithmeticOverflow)?;
            } else {
                out[index - ctx.n] = out[index - ctx.n]
                    .checked_sub(product)
                    .ok_or(Error::ArithmeticOverflow)?;
            }
        }
    }
    Ok(out)
}
pub fn combine_witnesses(
    ctx: &RingContext,
    coefficients: &[IntegerPolynomial],
    witnesses: &[Witness],
) -> Result<Witness> {
    if coefficients.len() != witnesses.len() || witnesses.is_empty() {
        return Err(Error::Dimension("witness combination count".into()));
    }
    let width = witnesses[0].len();
    let mut out = vec![vec![0i128; ctx.n]; width];
    for (c, w) in coefficients.iter().zip(witnesses) {
        if w.len() != width || c.len() != ctx.n {
            return Err(Error::Dimension("witness combination shape".into()));
        }
        for (o, a) in out.iter_mut().zip(w) {
            let product = integer_mul(ctx, c, a)?;
            for (x, y) in o.iter_mut().zip(product) {
                *x = x.checked_add(y).ok_or(Error::ArithmeticOverflow)?;
            }
        }
    }
    Ok(out)
}
pub fn validate_small(ctx: &RingContext, c: &SmallChallenge, bound: i128) -> Result<()> {
    if c.len() != ctx.n {
        return Err(Error::Dimension("small challenge coefficient count".into()));
    }
    if bound < 0 {
        return Err(Error::InvalidParameter("negative challenge bound".into()));
    }
    let mut norm = 0i128;
    for &x in c {
        norm = norm
            .checked_add(x.checked_abs().ok_or(Error::ArithmeticOverflow)?)
            .ok_or(Error::ArithmeticOverflow)?;
    }
    if norm > bound {
        return Err(Error::BoundExceeded("small challenge operator norm".into()));
    }
    Ok(())
}
