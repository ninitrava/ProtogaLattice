//! A unital diagonal copy of F_(q^4) inside R_q = `F_q[X]/(X^64+1)`.
//!
//! This is the explicitly selected challenge-domain variant: rerandomization
//! challenges may use this field without entering the integer witness update.
//! It is not the small challenge set used for the final folding coefficients.
//!
//! For the pinned q = 33 mod 64, choose the smallest integer g>=2 such that
//! omega=g^((q-1)/32) has order32. Put r_i=omega^(2i+1). The factors of X^64+1
//! are X^4-r_i. Identify factor i with `F=F_q[z]/(z^4-omega)` by X -> z^(2i+1).
//! The inverse sends z to X^a_i, a_i=(2i+1)^(-1) mod128. Combining these images
//! with CRT idempotents gives h, and a -> a_0+a_1*h+a_2*h^2+a_3*h^3 is the
//! diagonal embedding. Every nonzero element of its image is a unit of R_q.

use crate::{
    paper_params::{Q70, Q74},
    Error, Result, Ring, RingContext,
};

pub type FieldElement = [u128; 4];

#[derive(Clone, Debug)]
pub struct CrtField {
    ctx: RingContext,
    omega: u128,
    roots: [u128; 16],
    idempotents: Vec<Ring>,
    basis: [Ring; 4],
}

impl CrtField {
    pub fn new(ctx: &RingContext) -> Result<Self> {
        if ctx.n != 64 || ![Q70, Q74].contains(&ctx.q) || ctx.q % 64 != 33 {
            return Err(Error::InvalidParameter(
                "CRT field requires N=64 and a pinned q=33 mod64".into(),
            ));
        }
        RingContext::new(ctx.q, ctx.n)?;
        let mut g = 2;
        let omega = loop {
            let candidate = ctx.fpow(g, (ctx.q - 1) / 32);
            if ctx.fpow(candidate, 16) == ctx.q - 1 {
                break candidate;
            }
            g += 1;
            if g >= ctx.q {
                return Err(Error::InvalidParameter(
                    "no primitive order32 root found".into(),
                ));
            }
        };
        let roots = std::array::from_fn(|i| ctx.fpow(omega, (2 * i + 1) as u128));
        let inv16 = ctx.finv(16)?;
        let mut idempotents = Vec::with_capacity(16);
        let mut h = ctx.zero();
        for (i, &root) in roots.iter().enumerate() {
            // E_i=(1/16) sum_{j=0}^{15} r_i^(-j) X^(4j).
            let inverse_root = ctx.finv(root)?;
            let mut coefficient = inv16;
            let mut idempotent = ctx.zero();
            for j in 0..16 {
                idempotent.0[4 * j] = coefficient;
                coefficient = ctx.fmul(coefficient, inverse_root);
            }
            let odd = 2 * i + 1;
            // Every odd residue modulo128 has exactly one inverse.
            let exponent = (1..128)
                .find(|a| odd * a % 128 == 1)
                .ok_or_else(|| Error::InvalidParameter("missing odd-residue inverse".into()))?;
            let factor = ctx.fpow(root, (exponent / 4) as u128);
            let offset = exponent % 4;
            // Degree(E_i)+offset <=63, so this product needs no reduction.
            for j in 0..16 {
                let index = 4 * j + offset;
                h.0[index] = ctx.fadd(h.0[index], ctx.fmul(idempotent.0[4 * j], factor));
            }
            idempotents.push(idempotent);
        }
        let h2 = ctx.mul(&h, &h)?;
        let h3 = ctx.mul(&h2, &h)?;
        let h4 = ctx.mul(&h2, &h2)?;
        if h4 != ctx.scale(&ctx.one(), omega)? {
            return Err(Error::InvalidParameter(
                "CRT generator fails its field polynomial".into(),
            ));
        }
        Ok(Self {
            ctx: ctx.clone(),
            omega,
            roots,
            idempotents,
            basis: [ctx.one(), h, h2, h3],
        })
    }

    pub fn omega(&self) -> u128 {
        self.omega
    }
    pub fn generator(&self) -> &Ring {
        &self.basis[1]
    }
    pub fn factor_roots(&self) -> &[u128; 16] {
        &self.roots
    }
    pub fn idempotents(&self) -> &[Ring] {
        &self.idempotents
    }

    fn validate_element(&self, value: &FieldElement) -> Result<()> {
        if value.iter().any(|&a| a >= self.ctx.q) {
            return Err(Error::InvalidProof(
                "noncanonical CRT-field coefficient".into(),
            ));
        }
        Ok(())
    }

    pub fn embed(&self, value: &FieldElement) -> Result<Ring> {
        self.validate_element(value)?;
        let mut out = self.ctx.zero();
        for (a, basis) in value.iter().zip(&self.basis) {
            out = self.ctx.add(&out, &self.ctx.scale(basis, *a)?)?;
        }
        Ok(out)
    }

    pub fn field_mul(&self, a: &FieldElement, b: &FieldElement) -> Result<FieldElement> {
        self.validate_element(a)?;
        self.validate_element(b)?;
        let mut out = [0; 4];
        for (i, &x) in a.iter().enumerate() {
            for (j, &y) in b.iter().enumerate() {
                let mut product = self.ctx.fmul(x, y);
                if i + j >= 4 {
                    product = self.ctx.fmul(product, self.omega);
                }
                out[(i + j) % 4] = self.ctx.fadd(out[(i + j) % 4], product);
            }
        }
        Ok(out)
    }

    /// Project to factor0, where X maps to z, then re-embed to check all factors.
    /// A valid arbitrary ring element need not belong to this field image.
    pub fn decode(&self, value: &Ring) -> Result<FieldElement> {
        self.ctx.validate(value)?;
        let mut out = [0; 4];
        let mut power = 1;
        for block in value.0.chunks_exact(4) {
            for (j, &coefficient) in block.iter().enumerate() {
                out[j] = self.ctx.fadd(out[j], self.ctx.fmul(coefficient, power));
            }
            power = self.ctx.fmul(power, self.omega);
        }
        if self.embed(&out)? != *value {
            return Err(Error::InvalidProof(
                "ring element is outside the diagonal CRT field".into(),
            ));
        }
        Ok(out)
    }

    pub fn contains(&self, value: &Ring) -> bool {
        self.decode(value).is_ok()
    }

    /// Invert in `F_q[z]/(z^4-omega)` using polynomial extended Euclid. This
    /// avoids representing the approximately296-bit exponent q^4-2 in u128.
    pub fn inverse(&self, value: &FieldElement) -> Result<FieldElement> {
        self.validate_element(value)?;
        if value.iter().all(|&a| a == 0) {
            return Err(Error::InvalidParameter("zero has no field inverse".into()));
        }
        let modulus = vec![self.ctx.fsub(0, self.omega), 0, 0, 0, 1];
        let mut r0 = modulus.clone();
        let mut r1 = value.to_vec();
        trim(&mut r1);
        let mut t0 = Vec::new();
        let mut t1 = vec![1];
        while !r1.is_empty() {
            let (quotient, remainder) = divide_polynomials(&self.ctx, &r0, &r1)?;
            let next_t = subtract_polynomials(
                &self.ctx,
                &t0,
                &multiply_polynomials(&self.ctx, &quotient, &t1),
            );
            (r0, r1) = (r1, remainder);
            (t0, t1) = (t1, next_t);
        }
        if r0.len() != 1 {
            return Err(Error::InvalidParameter(
                "field element is not invertible".into(),
            ));
        }
        let scale = self.ctx.finv(r0[0])?;
        for coefficient in &mut t0 {
            *coefficient = self.ctx.fmul(*coefficient, scale);
        }
        let (_, reduced) = divide_polynomials(&self.ctx, &t0, &modulus)?;
        let mut out = [0; 4];
        out[..reduced.len()].copy_from_slice(&reduced);
        Ok(out)
    }
}

fn trim(p: &mut Vec<u128>) {
    while p.last() == Some(&0) {
        p.pop();
    }
}

fn subtract_polynomials(ctx: &RingContext, a: &[u128], b: &[u128]) -> Vec<u128> {
    let mut out = vec![0; a.len().max(b.len())];
    for (i, coefficient) in out.iter_mut().enumerate() {
        *coefficient = ctx.fsub(
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
    }
    trim(&mut out);
    out
}

fn multiply_polynomials(ctx: &RingContext, a: &[u128], b: &[u128]) -> Vec<u128> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    // These are internal degree-at-most-four Euclidean-algorithm polynomials.
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = ctx.fadd(out[i + j], ctx.fmul(x, y));
        }
    }
    trim(&mut out);
    out
}

fn divide_polynomials(
    ctx: &RingContext,
    numerator: &[u128],
    denominator: &[u128],
) -> Result<(Vec<u128>, Vec<u128>)> {
    let mut remainder = numerator.to_vec();
    let mut divisor = denominator.to_vec();
    trim(&mut remainder);
    trim(&mut divisor);
    let leading = divisor
        .last()
        .copied()
        .ok_or_else(|| Error::InvalidParameter("division by zero polynomial".into()))?;
    if remainder.len() < divisor.len() {
        return Ok((Vec::new(), remainder));
    }
    let inverse_leading = ctx.finv(leading)?;
    let mut quotient = vec![0; remainder.len() - divisor.len() + 1];
    while !remainder.is_empty() && remainder.len() >= divisor.len() {
        let shift = remainder.len() - divisor.len();
        let factor = ctx.fmul(*remainder.last().unwrap(), inverse_leading);
        quotient[shift] = ctx.fadd(quotient[shift], factor);
        for (i, &coefficient) in divisor.iter().enumerate() {
            remainder[i + shift] = ctx.fsub(remainder[i + shift], ctx.fmul(factor, coefficient));
        }
        trim(&mut remainder);
    }
    trim(&mut quotient);
    Ok((quotient, remainder))
}
