# Figure 2 implementation contract

The public input is a commitment key `A`, a polynomial relation `f`, an incoming
accumulator `(t0, beta, e)`, and `k` ordered fresh commitments. The prover also
receives integer witnesses `w0,...,wk`. The input relations are
`A w0 = t0`, `sum_i pow_i(beta) f_i(w0) = e`, and, for each fresh witness,
`A wj = tj` and `f(wj)=0`. Their coefficient infinity bounds are `gamma` and `B`.
All relation/commitment equations use `Rq = Zq[X]/(X^64+1)` in paper profiles;
witness updates use exact integers, without modular reduction to conceal growth.

`Relation` supplies numerical and affine-polynomial evaluation plus a semantic
descriptor. As in Definition 5, the public validator requires `f(0)=0`.
`R1csRelation` represents sparse rows `(Ai w)(Bi w)-Ci w` with canonical scalar
matrix coefficients. There is no implicit constant-one wire or implicit public
input. Adapting a compiler format with either convention requires explicit
statement binding; the current adapter accepts explicit matrices in memory.

## Source-to-code mapping

| Figure 2 computation | Implementation |
|---|---|
| `delta, delta^2, delta^4, ...` | `pgl-fold/src/common.rs::delta_vector` |
| Rerandomization polynomial `F` | `common.rs::rerandomization_coefficients` |
| Send nonconstant `F` coefficients before `alpha` | `prover.rs`, `verifier.rs` |
| `beta* = beta + alpha delta_vector` | `common.rs::update_beta` |
| Staircase affine witness with `Y_k=1` | `common.rs::symbolic_coefficients`, `quotient.rs::affine_witness` |
| `H-Y0 F(alpha) = sum K_rs Y_r(1-Y_s)` | `quotient.rs::divide_ideal` |
| Quotient dimensions and degree at most `d-2` | `quotient.rs::validate_quotients` |
| Integer witness, commitment and error updates | `common.rs::output`, `prover.rs` |

The division uses graded lexicographic leading terms and an explicit divisor
ordering. It rejects a nonzero remainder and requires no division by a ring
element: every generator has leading coefficient `-1`. The incoming accumulator
coefficient is `c0=y0`, and `ck=1-y_(k-1)`.

The protocol calls the transcript in this order:

1. Absorb the versioned public context, parameters, relation descriptor, key,
   incoming accumulator, and ordered fresh commitments.
2. Obtain `delta`; absorb `F1,...,Ft`; obtain `alpha`.
3. Absorb all `K_rs` after constructing/checking their dimensions and degrees.
4. Obtain the `k` challenges `y_j` and update the accumulator.

The user's subsequent sampling specification refines the printed figure:
`delta` and `alpha` belong to a CRT-embedded field, while the `y_j` belong to the
bounded coefficient/l1 ball. The transcript distinguishes ring challenges from
short integer challenges. The former never multiply the integer witnesses.
The implemented sampler and diagonal embedding are specified in
[Challenge domains and sampling](challenges.md).

## API and accounting

`pgl_fold::prove` validates supplied witnesses/openings, constructs the proof
messages and returns `(proof, next_accumulator, next_witness)`.
`prove_profiled` performs exactly the same computation and additionally returns
wall-clock durations for input validation, folding and their total.
`verify` uses public data and the proof messages only.

`ProtocolParams::validate_fold` checks only standalone Fold requirements,
including
`gamma_prime >= T*gamma + ((2*k-1)*T+1)*B`.
Boot/RP/horizon fields are retained as paper-profile metadata and impose no
standalone Fold restrictions. `ProtocolParams::validate` additionally checks the
paper's stable-cycle metadata; that does not implement a cycle.

Residues and field challenges use `u128`. Scalar transcript encodings contain
16 little-endian bytes per residue; structural lengths/exponents use 8 bytes.
The encoding version differs from the original u64 prototype. These are
reference encodings, not the paper's bit-packed communication counts. Typed Rust
proof objects and transcript encoders are provided; an untrusted-network proof
decoder is not included.

The live transcript is an interactive verifier oracle with OS randomness. It
does not derive challenges by hashing prover messages. The sampler's domain
descriptor is part of the bound public context, and scripted replay is used for
independent verification of a recorded interaction.

The current key is dense and is encoded in full when binding the public context.
Sparse R1CS avoids exponent vectors of length `m`, but affine rows and witnesses
are still materialized. No NTT, SIMD, GPU, parallel proving, streaming key store,
or final decider is implemented. Measurements describe this implementation.

## Validation

Tests cover prime certificates, independent wide-product/inverse checks,
degree-64 negacyclic convolution, canonical encodings, sparse R1CS semantics and
malformed matrices, generated circuit witnesses, all folding arities at both
modulus sizes, degree-five quotients, and rerandomization with `t=3`.

Honest executions are checked by independent public verification, matching
transcript traces, recomputing the output commitment, and evaluating the final
weighted relation on the returned witness. Adversarial tests exercise invalid
input witnesses/accumulators, malformed quotients and changed messages. A changed
message can create a false pending accumulator without an immediate verifier
error; the independent output-equation test detects that distinction.

These are implementation checks, not a proof of knowledge soundness, zero
knowledge, or concrete 128-bit security.

