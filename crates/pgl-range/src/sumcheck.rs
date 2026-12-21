//! One base-field sumcheck for ternarity and the selected reconstruction identities.
//! The prover restricts dense MLE tables in MSB-first order. The verifier
//! reconstructs the final scalar equation independently from ring evaluations.
use crate::{err, scalar, BatchWitnesses, Layout, SumcheckRound, TerminalMessage};
use pgl_core::*;

pub(crate) struct Sumcheck {
    pub tau: Vec<u128>,
    pub rho: u128,
    pub point: Vec<u128>,
    claim: u128,
}

impl Sumcheck {
    pub fn start(
        ctx: &RingContext,
        layout: &Layout,
        transcript: &mut impl Transcript,
    ) -> Result<Self> {
        let tau = (0..layout.mu)
            .map(|_| scalar(ctx, transcript, "rp/tau"))
            .collect::<Result<_>>()?;
        Ok(Self {
            tau,
            rho: scalar(ctx, transcript, "rp/rho")?,
            point: Vec::with_capacity(layout.mu),
            claim: 0,
        })
    }

    pub fn accept(
        &mut self,
        ctx: &RingContext,
        round: &SumcheckRound,
        transcript: &mut impl Transcript,
    ) -> Result<u128> {
        let c = &round.coefficients;
        if c.is_empty() || c.len() > 5 || c.iter().any(|&v| v >= ctx.q) {
            return Err(err("invalid degree-four sumcheck polynomial"));
        }
        let at_one = c.iter().fold(0, |acc, &a| ctx.fadd(acc, a));
        if ctx.fadd(c[0], at_one) != self.claim {
            return Err(err("sumcheck endpoint sum"));
        }
        transcript.absorb("rp/sumcheck", &encode_scalars(c))?;
        let r = scalar(ctx, transcript, "rp/sc-challenge")?;
        self.claim = c.iter().rev().fold(0, |v, &a| ctx.fadd(ctx.fmul(v, r), a));
        self.point.push(r);
        Ok(r)
    }

    pub fn check_terminal(
        &self,
        params: &ProtocolParams,
        layout: &Layout,
        msg: &TerminalMessage,
    ) -> Result<()> {
        let ctx = &params.ring;
        if msg.inputs_at_new.len() != params.fold_arity + 1 || self.point.len() != layout.mu {
            return Err(err("terminal evaluation count or sumcheck length"));
        }
        ctx.validate(&msg.side_at_new)?;
        // Lemma 5 splits after the ring index, whereas the reconstruction
        // terms split after the limb index. These are different coordinates.
        let r2 = &self.point[layout.ell_hat..];
        let project = |v: &Ring| {
            ctx.validate(v)?;
            mle_scalar(ctx, &v.0, r2)
        };
        let yd = project(&msg.digit_at_new)?;
        let y0 = project(&msg.inputs_at_new[0])?;
        if msg.folded_at_new.is_some() != layout.includes_folded() {
            return Err(err("unexpected folded evaluation scope"));
        }
        let ternary = |y| ctx.fmul(y, ctx.fsub(ctx.fmul(y, y), 1));
        let mut t = ternary(yd);
        let mut power = self.rho;
        for v in &msg.inputs_at_new[1..] {
            t = ctx.fadd(t, ctx.fmul(power, ternary(project(v)?)));
            power = ctx.fmul(power, self.rho);
        }
        let (g0, g_mid) = layout.gadget_tables();
        let limb = &self.point[..layout.h];
        let reconstruct = |g: &[u128], y| -> Result<u128> {
            Ok(ctx.fsub(ctx.fmul(mle_scalar(ctx, g, limb)?, yd), y))
        };
        let mut consistency = ctx.fmul(power, reconstruct(&g0, y0)?);
        if let Some(mid) = &msg.folded_at_new {
            let term = reconstruct(&g_mid, project(mid)?)?;
            consistency = ctx.fadd(consistency, ctx.fmul(ctx.fmul(power, self.rho), term));
        }
        let expected = ctx.fadd(
            ctx.fmul(equality(ctx, &self.tau, &self.point)?, t),
            ctx.fmul(
                equality(ctx, &self.tau[layout.h..], &self.point[layout.h..])?,
                consistency,
            ),
        );
        if expected != self.claim {
            return Err(err("sumcheck terminal scalar equation"));
        }
        Ok(())
    }
}

/// Truth table of eq(tau, x), indexed by the bits of x, MSB first.
fn eq_table(ctx: &RingContext, tau: &[u128]) -> Vec<u128> {
    let mut table = vec![1];
    for &r in tau.iter().rev() {
        let n = table.len();
        table.resize(2 * n, 0);
        for i in 0..n {
            table[i + n] = ctx.fmul(r, table[i]);
            table[i] = ctx.fsub(table[i], table[i + n]);
        }
    }
    table
}

/// Intercept and slope of the MLE in the next variable, at Boolean suffix i.
fn affine(ctx: &RingContext, table: &[u128], i: usize) -> [u128; 2] {
    [table[i], ctx.fsub(table[i + table.len() / 2], table[i])]
}

fn bind(ctx: &RingContext, table: &mut Vec<u128>, r: u128) {
    let half = table.len() / 2;
    for i in 0..half {
        let [a, b] = affine(ctx, table, i);
        table[i] = ctx.fadd(a, ctx.fmul(b, r));
    }
    table.truncate(half);
}

fn add_product(ctx: &RingContext, out: &mut [u128; 5], [a, b]: [u128; 2], poly: &[u128]) {
    for (j, &v) in poly.iter().enumerate() {
        out[j] = ctx.fadd(out[j], ctx.fmul(a, v));
        out[j + 1] = ctx.fadd(out[j + 1], ctx.fmul(b, v));
    }
}

pub(crate) struct Tables {
    // (rho^j, z_j), with j = 0 denoting the packed digits here only.
    ternary: Vec<(u128, Vec<u128>)>,
    eq: Vec<u128>,
    eq_tail: Vec<u128>,
    gadget: Vec<u128>,
    target: Vec<u128>,
}

impl Tables {
    pub fn new(
        ctx: &RingContext,
        layout: &Layout,
        sc: &Sumcheck,
        digits: &Witness,
        w: &BatchWitnesses<'_>,
    ) -> Self {
        let size = layout.extended_width * ctx.n;
        let block = size / layout.blocks;
        let residue = |&x: &i128| x.rem_euclid(ctx.q as i128) as u128;
        let mut power = 1;
        let mut ternary = Vec::new();
        for vector in std::iter::once(digits).chain(w.fresh) {
            let mut table: Vec<_> = vector.iter().flatten().map(residue).collect();
            table.resize(size, 0);
            ternary.push((power, table));
            power = ctx.fmul(power, sc.rho);
        }

        // Linearity allows combining the two gadgets and targets before
        // restriction. The target lives in limb block zero only. The gadget
        // and eq_tail are independent of the suffix and limb, respectively.
        let (g0, g_mid) = layout.gadget_tables();
        let mut gadget = Vec::with_capacity(size);
        let mut target: Vec<_> = w.incoming.iter().flatten().map(residue).collect();
        if let Some(mid) = w.folded {
            for (a, b) in target.iter_mut().zip(mid.iter().flatten()) {
                *a = ctx.fadd(*a, ctx.fmul(sc.rho, residue(b)));
            }
        }
        for a in &mut target {
            *a = ctx.fmul(power, *a);
        }
        for (i, a) in g0.into_iter().enumerate() {
            let weight = if layout.includes_folded() {
                ctx.fadd(a, ctx.fmul(sc.rho, g_mid[i]))
            } else {
                a
            };
            gadget.resize(gadget.len() + block, ctx.fmul(power, weight));
        }
        target.resize(size, 0);
        Self {
            ternary,
            eq: eq_table(ctx, &sc.tau),
            eq_tail: eq_table(ctx, &sc.tau[layout.h..]).repeat(layout.blocks),
            gadget,
            target,
        }
    }

    pub fn round(&self, ctx: &RingContext) -> SumcheckRound {
        let mut coefficients = [0; 5];
        for i in 0..self.eq.len() / 2 {
            let mut cubic = [0; 4];
            for (weight, table) in &self.ternary {
                let [a, b] = affine(ctx, table, i);
                // (a + b X)^3 - (a + b X)
                let aa = ctx.fmul(a, a);
                let bb = ctx.fmul(b, b);
                let terms = [
                    ctx.fmul(a, ctx.fsub(aa, 1)),
                    ctx.fmul(b, ctx.fsub(ctx.fmul(3, aa), 1)),
                    ctx.fmul(ctx.fmul(3, a), bb),
                    ctx.fmul(b, bb),
                ];
                for (sum, v) in cubic.iter_mut().zip(terms) {
                    *sum = ctx.fadd(*sum, ctx.fmul(*weight, v));
                }
            }
            add_product(ctx, &mut coefficients, affine(ctx, &self.eq, i), &cubic);

            let [a, b] = affine(ctx, &self.gadget, i);
            let [c, d] = affine(ctx, &self.ternary[0].1, i);
            let [e, f] = affine(ctx, &self.target, i);
            let consistency = [
                ctx.fsub(ctx.fmul(a, c), e),
                ctx.fsub(ctx.fadd(ctx.fmul(a, d), ctx.fmul(b, c)), f),
                ctx.fmul(b, d),
            ];
            add_product(
                ctx,
                &mut coefficients,
                affine(ctx, &self.eq_tail, i),
                &consistency,
            );
        }
        SumcheckRound {
            coefficients: coefficients.to_vec(),
        }
    }

    pub fn bind(&mut self, ctx: &RingContext, r: u128) {
        for (_, t) in &mut self.ternary {
            bind(ctx, t, r);
        }
        for t in [
            &mut self.eq,
            &mut self.eq_tail,
            &mut self.gadget,
            &mut self.target,
        ] {
            bind(ctx, t, r);
        }
    }
}
