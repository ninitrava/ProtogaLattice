//! Sparse R1CS and multiplication circuits over the coefficient ring R_q.
//!
//! Rows express `(A_i w) (B_i w) - C_i w = 0`. Matrix coefficients are
//! canonical elements of Z_q, embedded as constant ring polynomials. There is
//! no implicit constant-one wire or unbound public input: every column is an
//! ordinary committed witness coordinate. Consequently every relation here
//! satisfies f(0)=0, as required by the paper's Definition 5.
//!
//! This adapter accepts explicit sparse matrices; it does not parse a file
//! format. Storage is proportional to the number of nonzero matrix entries,
//! without exponent vectors of length equal to the witness width.

use crate::{Error, MultiPoly, Relation, Result, Ring, RingContext, Witness};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseTerm {
    pub column: usize,
    pub coefficient: u128,
}

/// Entries in each linear combination must be strictly increasing by column,
/// with nonzero canonical coefficients. Empty combinations denote zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R1csRow {
    pub a: Vec<SparseTerm>,
    pub b: Vec<SparseTerm>,
    pub c: Vec<SparseTerm>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R1csRelation {
    pub width: usize,
    pub rows: Vec<R1csRow>,
}

fn validate_combination(ctx: &RingContext, width: usize, terms: &[SparseTerm]) -> Result<()> {
    let mut previous = None;
    for term in terms {
        if term.column >= width {
            return Err(Error::Dimension(
                "R1CS matrix column exceeds witness width".into(),
            ));
        }
        if term.coefficient == 0 || term.coefficient >= ctx.q {
            return Err(Error::InvalidParameter(
                "R1CS coefficient must be nonzero and canonical".into(),
            ));
        }
        if previous.is_some_and(|p| term.column <= p) {
            return Err(Error::InvalidParameter(
                "R1CS columns must be strictly increasing".into(),
            ));
        }
        previous = Some(term.column);
    }
    Ok(())
}

fn linear_value(ctx: &RingContext, terms: &[SparseTerm], witness: &[Ring]) -> Result<Ring> {
    let mut value = ctx.zero();
    for term in terms {
        value = ctx.add(&value, &ctx.scale(&witness[term.column], term.coefficient)?)?;
    }
    Ok(value)
}

fn linear_affine(
    ctx: &RingContext,
    variables: usize,
    terms: &[SparseTerm],
    witness: &[MultiPoly],
) -> Result<MultiPoly> {
    let mut value = MultiPoly::zero(variables);
    for term in terms {
        // Matrix entries are scalars, so scale coefficients directly instead
        // of invoking a full negacyclic product with a constant polynomial.
        let source = &witness[term.column];
        let scaled = MultiPoly {
            variables,
            terms: source
                .terms
                .iter()
                .map(|(powers, coefficient)| {
                    Ok((powers.clone(), ctx.scale(coefficient, term.coefficient)?))
                })
                .collect::<Result<_>>()?,
        };
        value = value.add(ctx, &scaled)?;
    }
    Ok(value)
}

fn evaluate_validated_row(ctx: &RingContext, row: &R1csRow, witness: &[Ring]) -> Result<Ring> {
    let a = linear_value(ctx, &row.a, witness)?;
    let b = linear_value(ctx, &row.b, witness)?;
    let c = linear_value(ctx, &row.c, witness)?;
    ctx.sub(&ctx.mul(&a, &b)?, &c)
}

fn evaluate_validated_affine_row(
    ctx: &RingContext,
    row: &R1csRow,
    witness: &[MultiPoly],
) -> Result<MultiPoly> {
    let variables = witness[0].variables;
    let a = linear_affine(ctx, variables, &row.a, witness)?;
    let b = linear_affine(ctx, variables, &row.b, witness)?;
    let c = linear_affine(ctx, variables, &row.c, witness)?;
    a.mul(ctx, &b)?.sub(ctx, &c)
}

impl R1csRelation {
    pub fn validate(&self, ctx: &RingContext) -> Result<()> {
        ctx.validate(&ctx.zero())?;
        if self.width == 0 || self.rows.is_empty() {
            return Err(Error::Dimension(
                "R1CS requires positive width and row count".into(),
            ));
        }
        for row in &self.rows {
            for terms in [&row.a, &row.b, &row.c] {
                validate_combination(ctx, self.width, terms)?;
            }
        }
        Ok(())
    }

    fn validate_witness(&self, ctx: &RingContext, witness: &[Ring]) -> Result<()> {
        if witness.len() != self.width {
            return Err(Error::Dimension("R1CS witness width".into()));
        }
        for value in witness {
            ctx.validate(value)?;
        }
        Ok(())
    }

    fn validate_affine_witness(&self, ctx: &RingContext, witness: &[MultiPoly]) -> Result<()> {
        if witness.len() != self.width || witness.is_empty() {
            return Err(Error::Dimension("affine R1CS witness width".into()));
        }
        for value in witness {
            value.validate(ctx)?;
            if value.variables != witness[0].variables {
                return Err(Error::Dimension(
                    "affine R1CS variable counts disagree".into(),
                ));
            }
        }
        Ok(())
    }

    /// Evaluate one row without allocating the complete vector of residuals.
    /// Matrix and witness validation is still performed by this reference API.
    pub fn evaluate_row(&self, ctx: &RingContext, index: usize, witness: &[Ring]) -> Result<Ring> {
        self.validate(ctx)?;
        self.validate_witness(ctx, witness)?;
        let row = self
            .rows
            .get(index)
            .ok_or_else(|| Error::Dimension("R1CS row index".into()))?;
        evaluate_validated_row(ctx, row, witness)
    }

    /// Affine counterpart to `evaluate_row`, useful for accumulating H rowwise.
    pub fn evaluate_affine_row(
        &self,
        ctx: &RingContext,
        index: usize,
        witness: &[MultiPoly],
    ) -> Result<MultiPoly> {
        self.validate(ctx)?;
        self.validate_affine_witness(ctx, witness)?;
        let row = self
            .rows
            .get(index)
            .ok_or_else(|| Error::Dimension("R1CS row index".into()))?;
        evaluate_validated_affine_row(ctx, row, witness)
    }
}

impl Relation for R1csRelation {
    fn witness_width(&self) -> usize {
        self.width
    }
    fn row_count(&self) -> usize {
        self.rows.len()
    }
    fn degree(&self) -> usize {
        2
    }

    fn evaluate(&self, ctx: &RingContext, witness: &[Ring]) -> Result<Vec<Ring>> {
        self.validate(ctx)?;
        self.validate_witness(ctx, witness)?;
        self.rows
            .iter()
            .map(|row| evaluate_validated_row(ctx, row, witness))
            .collect()
    }

    fn evaluate_affine(&self, ctx: &RingContext, witness: &[MultiPoly]) -> Result<Vec<MultiPoly>> {
        self.validate(ctx)?;
        self.validate_affine_witness(ctx, witness)?;
        self.rows
            .iter()
            .map(|row| evaluate_validated_affine_row(ctx, row, witness))
            .collect()
    }

    fn descriptor(&self, ctx: &RingContext) -> Result<Vec<u8>> {
        self.validate(ctx)?;
        let mut out = b"PGLv4/sparse-scalar-r1cs/v1".to_vec();
        out.extend_from_slice(&ctx.q.to_le_bytes());
        put_length(&mut out, ctx.n)?;
        put_length(&mut out, self.width)?;
        put_length(&mut out, self.rows.len())?;
        for row in &self.rows {
            for terms in [&row.a, &row.b, &row.c] {
                put_length(&mut out, terms.len())?;
                for term in terms {
                    put_length(&mut out, term.column)?;
                    out.extend_from_slice(&term.coefficient.to_le_bytes());
                }
            }
        }
        Ok(out)
    }
}

fn put_length(out: &mut Vec<u8>, value: usize) -> Result<()> {
    let value = u64::try_from(value).map_err(|_| Error::ArithmeticOverflow)?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

/// Gate i writes wire `input_count+i`; both operands must precede that wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MultiplyGate {
    pub left: usize,
    pub right: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiplicationCircuit {
    pub input_count: usize,
    pub gates: Vec<MultiplyGate>,
}

impl MultiplicationCircuit {
    pub fn validate(&self) -> Result<()> {
        if self.input_count == 0 || self.gates.is_empty() {
            return Err(Error::Dimension(
                "multiplication circuit requires inputs and gates".into(),
            ));
        }
        self.input_count
            .checked_add(self.gates.len())
            .ok_or(Error::ArithmeticOverflow)?;
        for (i, gate) in self.gates.iter().enumerate() {
            let output = self
                .input_count
                .checked_add(i)
                .ok_or(Error::ArithmeticOverflow)?;
            if gate.left >= output || gate.right >= output {
                return Err(Error::InvalidParameter(
                    "multiplication gate references an unavailable wire".into(),
                ));
            }
        }
        Ok(())
    }

    /// One input followed by `gates` squarings. Witness width is gates+1 and
    /// row count is gates; this is not silently padded to the paper's n=m.
    pub fn repeated_squaring(gates: usize) -> Result<Self> {
        if gates == 0 {
            return Err(Error::Dimension(
                "repeated-squaring gate count must be positive".into(),
            ));
        }
        gates.checked_add(1).ok_or(Error::ArithmeticOverflow)?;
        let circuit = Self {
            input_count: 1,
            gates: (0..gates)
                .map(|i| MultiplyGate { left: i, right: i })
                .collect(),
        };
        circuit.validate()?;
        Ok(circuit)
    }

    pub fn compile(&self, ctx: &RingContext) -> Result<R1csRelation> {
        self.validate()?;
        let unit = |column| {
            vec![SparseTerm {
                column,
                coefficient: 1,
            }]
        };
        let relation = R1csRelation {
            width: self.input_count + self.gates.len(),
            rows: self
                .gates
                .iter()
                .enumerate()
                .map(|(i, gate)| R1csRow {
                    a: unit(gate.left),
                    b: unit(gate.right),
                    c: unit(self.input_count + i),
                })
                .collect(),
        };
        relation.validate(ctx)?;
        Ok(relation)
    }

    /// Compute every gate in R_q and return canonical centered integer lifts.
    /// This does not impose a norm bound. Monomial inputs with coefficient +/-1
    /// produce ternary witnesses; other inputs may exceed the fresh bound B=1.
    pub fn witness(&self, ctx: &RingContext, inputs: &[Ring]) -> Result<Witness> {
        self.validate()?;
        if inputs.len() != self.input_count {
            return Err(Error::Dimension(
                "multiplication-circuit input count".into(),
            ));
        }
        for input in inputs {
            ctx.validate(input)?;
        }
        let mut wires = Vec::with_capacity(self.input_count + self.gates.len());
        wires.extend_from_slice(inputs);
        for gate in &self.gates {
            wires.push(ctx.mul(&wires[gate.left], &wires[gate.right])?);
        }
        wires.iter().map(|wire| ctx.centered(wire)).collect()
    }
}
