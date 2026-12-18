use crate::{Error, Result, Ring, RingContext};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiPoly {
    pub variables: usize,
    pub terms: BTreeMap<Vec<usize>, Ring>,
}
const MAX_REFERENCE_TERMS: usize = 1_000_000;
fn nonzero(a: &Ring) -> bool {
    a.0.iter().any(|&v| v != 0)
}
impl MultiPoly {
    pub fn zero(variables: usize) -> Self {
        Self {
            variables,
            terms: BTreeMap::new(),
        }
    }
    pub fn constant(variables: usize, value: Ring) -> Self {
        let mut p = Self::zero(variables);
        if nonzero(&value) {
            p.terms.insert(vec![0; variables], value);
        }
        p
    }
    pub fn variable(ctx: &RingContext, variables: usize, index: usize) -> Result<Self> {
        if index >= variables {
            return Err(Error::Dimension("polynomial variable index".into()));
        }
        let mut exponent = vec![0; variables];
        exponent[index] = 1;
        let mut terms = BTreeMap::new();
        terms.insert(exponent, ctx.one());
        Ok(Self { variables, terms })
    }
    pub fn degree(&self) -> usize {
        self.terms
            .iter()
            .filter(|(_, c)| nonzero(c))
            .map(|(e, _)| e.iter().fold(0usize, |x, &y| x.saturating_add(y)))
            .max()
            .unwrap_or(0)
    }
    pub fn validate(&self, ctx: &RingContext) -> Result<()> {
        if self.terms.len() > MAX_REFERENCE_TERMS {
            return Err(Error::Unsupported("reference polynomial term limit".into()));
        }
        for (e, c) in &self.terms {
            if e.len() != self.variables {
                return Err(Error::Dimension("polynomial exponent arity".into()));
            }
            e.iter().try_fold(0usize, |x, &y| {
                x.checked_add(y).ok_or(Error::ArithmeticOverflow)
            })?;
            ctx.validate(c)?;
        }
        Ok(())
    }
    fn add_term(&mut self, ctx: &RingContext, e: Vec<usize>, c: Ring) -> Result<()> {
        let c = if let Some(old) = self.terms.get(&e) {
            ctx.add(old, &c)?
        } else {
            c
        };
        if nonzero(&c) {
            self.terms.insert(e, c);
        } else {
            self.terms.remove(&e);
        }
        if self.terms.len() > MAX_REFERENCE_TERMS {
            return Err(Error::Unsupported("reference polynomial term limit".into()));
        }
        Ok(())
    }
    pub fn add(&self, ctx: &RingContext, other: &Self) -> Result<Self> {
        self.validate(ctx)?;
        other.validate(ctx)?;
        if self.variables != other.variables {
            return Err(Error::Dimension("polynomial addition arity".into()));
        }
        let mut result = Self::zero(self.variables);
        for (e, c) in self.terms.iter().chain(other.terms.iter()) {
            result.add_term(ctx, e.clone(), c.clone())?;
        }
        Ok(result)
    }
    pub fn sub(&self, ctx: &RingContext, other: &Self) -> Result<Self> {
        self.add(ctx, &other.scale(ctx, &ctx.constant(-1))?)
    }
    pub fn mul(&self, ctx: &RingContext, other: &Self) -> Result<Self> {
        self.validate(ctx)?;
        other.validate(ctx)?;
        if self.variables != other.variables {
            return Err(Error::Dimension("polynomial multiplication arity".into()));
        }
        let mut result = Self::zero(self.variables);
        for (e, a) in &self.terms {
            for (f, b) in &other.terms {
                let powers = e
                    .iter()
                    .zip(f)
                    .map(|(&x, &y)| x.checked_add(y).ok_or(Error::ArithmeticOverflow))
                    .collect::<Result<Vec<_>>>()?;
                let c = ctx.mul(a, b)?;
                result.add_term(ctx, powers, c)?;
            }
        }
        Ok(result)
    }
    pub fn scale(&self, ctx: &RingContext, c: &Ring) -> Result<Self> {
        self.validate(ctx)?;
        ctx.validate(c)?;
        let mut result = Self::zero(self.variables);
        for (e, a) in &self.terms {
            result.add_term(ctx, e.clone(), ctx.mul(a, c)?)?;
        }
        Ok(result)
    }
    pub fn evaluate(&self, ctx: &RingContext, point: &[Ring]) -> Result<Ring> {
        self.validate(ctx)?;
        if point.len() != self.variables {
            return Err(Error::Dimension("polynomial evaluation point".into()));
        }
        for a in point {
            ctx.validate(a)?;
        }
        let mut out = ctx.zero();
        for (e, c) in &self.terms {
            let mut term = c.clone();
            for (&power, x) in e.iter().zip(point) {
                term = ctx.mul(&term, &ctx.pow(x, power)?)?;
            }
            out = ctx.add(&out, &term)?;
        }
        Ok(out)
    }
    pub fn pow(&self, ctx: &RingContext, mut exponent: usize) -> Result<Self> {
        self.validate(ctx)?;
        let mut out = Self::constant(self.variables, ctx.one());
        let mut base = self.clone();
        while exponent > 0 {
            if exponent & 1 == 1 {
                out = out.mul(ctx, &base)?;
            }
            exponent >>= 1;
            if exponent > 0 {
                base = base.mul(ctx, &base)?;
            }
        }
        Ok(out)
    }
    pub fn compose(&self, ctx: &RingContext, inputs: &[Self]) -> Result<Self> {
        self.validate(ctx)?;
        if inputs.len() != self.variables {
            return Err(Error::Dimension("polynomial substitution count".into()));
        }
        let variables = inputs.first().map_or(0, |p| p.variables);
        for p in inputs {
            p.validate(ctx)?;
            if p.variables != variables {
                return Err(Error::Dimension("polynomial substitution arity".into()));
            }
        }
        let mut out = Self::zero(variables);
        for (e, c) in &self.terms {
            let mut term = Self::constant(variables, c.clone());
            for (&power, p) in e.iter().zip(inputs) {
                term = term.mul(ctx, &p.pow(ctx, power)?)?;
            }
            out = out.add(ctx, &term)?;
        }
        Ok(out)
    }
}

pub trait Relation {
    fn witness_width(&self) -> usize;
    fn row_count(&self) -> usize;
    fn degree(&self) -> usize;
    fn evaluate(&self, ctx: &RingContext, w: &[Ring]) -> Result<Vec<Ring>>;
    fn evaluate_affine(&self, ctx: &RingContext, w: &[MultiPoly]) -> Result<Vec<MultiPoly>>;
    fn descriptor(&self, ctx: &RingContext) -> Result<Vec<u8>>;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseRelation {
    pub width: usize,
    pub rows: Vec<MultiPoly>,
}
impl SparseRelation {
    fn validate(&self, ctx: &RingContext) -> Result<()> {
        if self.width == 0 || self.rows.is_empty() {
            return Err(Error::Dimension("empty relation".into()));
        }
        for p in &self.rows {
            p.validate(ctx)?;
            if p.variables != self.width {
                return Err(Error::Dimension("relation row arity".into()));
            }
        }
        Ok(())
    }
}
impl Relation for SparseRelation {
    fn witness_width(&self) -> usize {
        self.width
    }
    fn row_count(&self) -> usize {
        self.rows.len()
    }
    fn degree(&self) -> usize {
        self.rows.iter().map(MultiPoly::degree).max().unwrap_or(0)
    }
    fn evaluate(&self, ctx: &RingContext, w: &[Ring]) -> Result<Vec<Ring>> {
        self.validate(ctx)?;
        if w.len() != self.width {
            return Err(Error::Dimension("relation witness width".into()));
        }
        self.rows.iter().map(|p| p.evaluate(ctx, w)).collect()
    }
    fn evaluate_affine(&self, ctx: &RingContext, w: &[MultiPoly]) -> Result<Vec<MultiPoly>> {
        self.validate(ctx)?;
        if w.len() != self.width {
            return Err(Error::Dimension("affine relation witness width".into()));
        }
        self.rows.iter().map(|p| p.compose(ctx, w)).collect()
    }
    fn descriptor(&self, ctx: &RingContext) -> Result<Vec<u8>> {
        self.validate(ctx)?;
        let mut out = b"PGLv4/sparse-relation/u128-v2".to_vec();
        out.extend_from_slice(&ctx.q.to_le_bytes());
        out.extend_from_slice(&(ctx.n as u64).to_le_bytes());
        out.extend_from_slice(&(self.width as u64).to_le_bytes());
        out.extend(crate::encode_polynomials(&self.rows));
        Ok(out)
    }
}
fn validate_weights(ctx: &RingContext, beta: &[Ring], count: usize) -> Result<()> {
    if count == 0 {
        return Err(Error::Dimension("empty weighted relation".into()));
    }
    let t = if count == 1 {
        0
    } else {
        usize::BITS as usize - (count - 1).leading_zeros() as usize
    };
    if beta.len() != t {
        return Err(Error::Dimension(
            "weighted relation challenge dimension".into(),
        ));
    }
    for b in beta {
        ctx.validate(b)?;
    }
    Ok(())
}
fn row_weight(ctx: &RingContext, beta: &[Ring], index: usize) -> Result<Ring> {
    let mut weight = ctx.one();
    for (j, b) in beta.iter().enumerate() {
        if (index >> (beta.len() - 1 - j)) & 1 == 1 {
            weight = ctx.mul(&weight, b)?;
        }
    }
    Ok(weight)
}
pub fn weighted_evaluation(ctx: &RingContext, beta: &[Ring], rows: &[Ring]) -> Result<Ring> {
    validate_weights(ctx, beta, rows.len())?;
    let mut out = ctx.zero();
    for (i, row) in rows.iter().enumerate() {
        out = ctx.add(&out, &ctx.mul(&row_weight(ctx, beta, i)?, row)?)?;
    }
    Ok(out)
}
pub fn weighted_polynomial(
    ctx: &RingContext,
    beta: &[Ring],
    rows: &[MultiPoly],
) -> Result<MultiPoly> {
    validate_weights(ctx, beta, rows.len())?;
    let mut out = MultiPoly::zero(rows[0].variables);
    for (i, row) in rows.iter().enumerate() {
        out = out.add(ctx, &row.scale(ctx, &row_weight(ctx, beta, i)?)?)?;
    }
    Ok(out)
}
pub fn evaluate_univariate(ctx: &RingContext, coefficients: &[Ring], x: &Ring) -> Result<Ring> {
    ctx.validate(x)?;
    let mut value = ctx.zero();
    for coefficient in coefficients.iter().rev() {
        value = ctx.add(&ctx.mul(&value, x)?, coefficient)?;
    }
    Ok(value)
}
fn validate_scalar_point(ctx: &RingContext, point: &[u128]) -> Result<()> {
    if point.iter().any(|&s| s >= ctx.q) {
        return Err(Error::InvalidProof(
            "noncanonical scalar evaluation point".into(),
        ));
    }
    Ok(())
}
fn validate_mle_length(len: usize, variables: usize) -> Result<()> {
    let expected = 1usize
        .checked_shl(u32::try_from(variables).map_err(|_| Error::ArithmeticOverflow)?)
        .ok_or(Error::ArithmeticOverflow)?;
    if len != expected {
        return Err(Error::Dimension(
            "MLE table must have exactly 2^point.len entries".into(),
        ));
    }
    Ok(())
}
pub fn mle_scalar(ctx: &RingContext, table: &[u128], point: &[u128]) -> Result<u128> {
    validate_mle_length(table.len(), point.len())?;
    validate_scalar_point(ctx, point)?;
    validate_scalar_point(ctx, table)?;
    let mut values = table.to_vec();
    for &r in point {
        let half = values.len() / 2;
        for i in 0..half {
            values[i] = ctx.fadd(
                ctx.fmul(ctx.fsub(1, r), values[i]),
                ctx.fmul(r, values[i + half]),
            );
        }
        values.truncate(half);
    }
    Ok(values[0])
}
pub fn mle_ring(ctx: &RingContext, table: &[Ring], point: &[u128]) -> Result<Ring> {
    validate_mle_length(table.len(), point.len())?;
    validate_scalar_point(ctx, point)?;
    for a in table {
        ctx.validate(a)?;
    }
    let mut values = table.to_vec();
    for &r in point {
        let half = values.len() / 2;
        for i in 0..half {
            values[i] = ctx.add(
                &ctx.scale(&values[i], ctx.fsub(1, r))?,
                &ctx.scale(&values[i + half], r)?,
            )?;
        }
        values.truncate(half);
    }
    Ok(values[0].clone())
}
pub fn equality(ctx: &RingContext, a: &[u128], b: &[u128]) -> Result<u128> {
    if a.len() != b.len() {
        return Err(Error::Dimension("equality polynomial points".into()));
    }
    validate_scalar_point(ctx, a)?;
    validate_scalar_point(ctx, b)?;
    Ok(a.iter().zip(b).fold(1, |v, (&x, &y)| {
        ctx.fmul(
            v,
            ctx.fadd(ctx.fmul(x, y), ctx.fmul(ctx.fsub(1, x), ctx.fsub(1, y))),
        )
    }))
}
/// Restrict the ring-valued MLE to r(X)=r0+X(r1-r0), in MSB-first order.
pub fn line_polynomial(
    ctx: &RingContext,
    table: &[Ring],
    r0: &[u128],
    r1: &[u128],
) -> Result<Vec<Ring>> {
    if r0.len() != r1.len() {
        return Err(Error::Dimension("line endpoint dimension".into()));
    }
    validate_mle_length(table.len(), r0.len())?;
    validate_scalar_point(ctx, r0)?;
    validate_scalar_point(ctx, r1)?;
    let mut values = Vec::with_capacity(table.len());
    for a in table {
        ctx.validate(a)?;
        values.push(vec![a.clone()]);
    }
    for (&a, &b) in r0.iter().zip(r1) {
        let half = values.len() / 2;
        let delta = ctx.fsub(b, a);
        for i in 0..half {
            let len = values[i].len();
            let mut out = vec![ctx.zero(); len + 1];
            for j in 0..len {
                let left = &values[i][j];
                let right = &values[i + half][j];
                out[j] = ctx.add(
                    &out[j],
                    &ctx.add(&ctx.scale(left, ctx.fsub(1, a))?, &ctx.scale(right, a)?)?,
                )?;
                out[j + 1] = ctx.add(&out[j + 1], &ctx.scale(&ctx.sub(right, left)?, delta)?)?;
            }
            values[i] = out;
        }
        values.truncate(half);
    }
    Ok(values.remove(0))
}
