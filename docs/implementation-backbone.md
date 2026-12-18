# ProtogaLattice v4: folding implementation backbone

This Rust workspace implements a small-parameter reference path for the three modules requested: Relaxed Folding, Relaxed Bootstrapping and the Folding Range Proof. Its only construction sources are the supplied ProtogaLattice v4 manuscript and the implementation specification produced in this chat. No SuperNeo adapter, external construction, decider or final argument is used.

The source manuscript is the 35-page `ProtogaLattice_v4 (1).pdf`, SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`. The cycle order follows Proposition 1 on page 12: Relaxed Fold, Relaxed Boot, then one batched range proof covering the original main witness, the intermediate folded witness and the fresh witnesses.

## Workspace and dependency direction

```text
crates/
  pgl-core/          shared arithmetic, polynomials, commitments, state and transcript
  pgl-fold/          Figure 2: relaxed folding and the quotient-ideal computation
  pgl-boot/          Figure 3: signed digit decomposition and relaxed bootstrapping
  pgl-range/         Figure 5: exact ternary gadgets, sumcheck and side accumulation
  pgl-cycle/         Proposition 1: coordinated prover and public-data verifier
```

`pgl-core` has no dependencies. `pgl-fold` and `pgl-range` depend on it. `pgl-boot` additionally reuses the quotient machinery from `pgl-fold`. `pgl-cycle` composes the three protocols. The workspace currently needs no third-party Rust crates.

```mermaid
flowchart LR
  I[Incoming main accumulator and fresh instances] --> F[Relaxed Folding]
  F --> M[Intermediate main accumulator]
  M --> B[Relaxed Bootstrapping]
  B --> O[Next main accumulator]
  I --> R[Folding Range Proof]
  M --> R
  S[Incoming range accumulator] --> R
  R --> T[Next range accumulator]
  O --> P[Pending cycle state]
  T --> P
```

The RP witness includes the intermediate Fold output, not the post-Boot witness. The transcript places RP after Boot and binds all preceding messages. This order matters for the two-stage extraction interface described by the paper; an extractor itself is not part of this reference code.

## Shared primitives

| File | Responsibility |
|---|---|
| `pgl-core/src/arithmetic.rs` | Prime-field operations, direct negacyclic ring arithmetic, canonical residues, checked integer witness arithmetic, norms, Ajtai commitments and shared-prefix keys |
| `pgl-core/src/polynomial.rs` | Sparse multivariate polynomials, substitution into an affine witness, application relation interface, weighted relation evaluation, scalar/ring MLEs and line restriction |
| `pgl-core/src/protocol.rs` | Parameters, honest growth inequalities and main/range instance types |
| `pgl-core/src/transcript.rs` | Absorb/challenge interface, canonical length-framed encodings and an explicitly scripted test oracle |
| `pgl-core/src/lib.rs` | Public exports, checked error types and integer witness aliases |

`Witness` consists of integer coefficient vectors. `Ring` consists of canonical residues modulo `q`. These are deliberately distinct: modular reduction cannot be used to conceal integer witness growth. Small ring challenges retain their integer representatives when witnesses are combined. The reference enforces an l1 bound on each challenge, which suffices for its multiplication operator bound; it does not certify a strong sampling set or sample from one.

The `Relation` trait provides `evaluate`, `evaluate_affine` and a canonical descriptor. `SparseRelation` is the concrete reference implementation. A custom relation implementation must make those two evaluation methods agree and bind its semantics in the descriptor. The coordinator requires `f(0)=0`.

## Relaxed Folding

The `pgl-fold` crate exposes `prove` and `verify`, with typed `FoldProof` messages. Its implementation follows Figure 2:

Its source files are `messages.rs`, `prover.rs`, `verifier.rs`, `common.rs`, and `quotient.rs`, with crate exports in `lib.rs` and targeted checks in `tests.rs`.

1. Sample `delta`, then construct the rerandomization polynomial using `delta^(2^j)`.
2. Send the nonconstant coefficients of `F`; sample `alpha` afterward.
3. Compose the relation with the staircase affine witness in the `Y` variables.
4. Divide the residual by the monic generators corresponding to `Z_rs=Y_r(1-Y_s)`. Emit quotients with the sign required for `Z_rs`.
5. Enforce the quotient count, variable count and total-degree bound `d-2` before sampling the folding challenges.
6. Update the public commitment and weighted error; update the integer witness on the prover side.

The old accumulator coefficient is `c_0=y_0`. It is not fixed to one. The verifier computes the next public instance from the messages and public inputs without receiving the folded witness.

## Relaxed Bootstrapping

The `pgl-boot` crate exposes `prove` and `verify`, with typed `BootProof` messages. It implements Figure 3:

Its source files are `messages.rs`, `prover.rs`, `verifier.rs`, and `common.rs`, with crate exports in `lib.rs` and targeted checks in `tests.rs`. It imports the shared ideal-division functions from `pgl-fold`.

1. Decompose each integer coefficient into bounded signed base-`b` digits, with exact integer recomposition.
2. Commit to each digit vector and evaluate its weighted relation. Include the zero ghost vector when constructing the affine polynomial.
3. Generate bounded-degree quotients using the same ideal machinery as Fold.
4. Check commitment recomposition and the polynomial recomposition equation at the public tuple `D_j=sum_(i=0)^j b^i`.
5. Sample the bootstrap challenges and update the main accumulator to the smaller honest bound.

The polynomial correction has the positive sign from v4. The reference sends every digit commitment and evaluation; it does not implement the optional compact encoding that omits reconstructible `T_0,E_0`.

## Folding Range Proof

The `pgl-range` crate provides `Layout`, `RangeInputs`, `RangeWitnesses`, `RangeProof`, `prove` and `verify`. The layout uses the exact-sum ternary gadgets described in the existing specification. It places the gadgets in disjoint limb blocks and pads to a power of two.

Its source files are `layout.rs`, `messages.rs`, `gadget.rs`, `field.rs`, the prover/verifier protocol in `lib.rs`, and targeted checks in `tests.rs`.

The protocol implements Figure 5 over the base field:

- Commit to the packed ternary digit witness and send evaluations at the incoming side point.
- Sample the batching point and scalar.
- Execute the full degree-at-most-four sumcheck for ternarity and both reconstruction constraints.
- Convert the final ring evaluations to coefficient evaluations and check the explicit final scalar equation.
- Sample the `k+3` independent small challenges and update the side commitment and integer witness additively.
- Construct the multilinear extension's restriction to the line between the old and new points. Check its degree and both endpoints before sampling the line challenge.
- Return the next side commitment, evaluation point and full ring evaluation.

The reference sumcheck enumerates a small Boolean cube and explicitly rejects layouts exceeding 1,024 extended coefficient entries. This makes its formulas inspectable but is not the scalable implementation intended for the paper's workloads. The final claims remain deferred in the range accumulator.

## Cycle coordinator and application entry points

| File | Responsibility |
|---|---|
| `pgl-cycle/src/context.rs` | Validate parameter/key/relation compatibility, initialize the zero state, and bind the complete public cycle context |
| `pgl-cycle/src/state.rs` | Separate public state, private witnesses and the pending output type |
| `pgl-cycle/src/proof.rs` | One aggregate message object containing Fold, Boot and RP proofs |
| `pgl-cycle/src/prover.rs` | Execute the three prover phases and check forward integer bounds |
| `pgl-cycle/src/verifier.rs` | Execute all immediate checks from public data and messages; return the next pending state |
| `pgl-cycle/examples/two_cycles.rs` | Runnable example with two successive cycles |
| `pgl-cycle/tests/cycles.rs` | Independent public-state agreement, transcript agreement, algebraic invariants, malformed messages and finite-horizon behavior |

The application-level sequence is:

```rust,ignore
let context = Context { params, key, extended_key, relation };
let (public, private) = context.initialize()?;
let (proof, expected, next_private) = prove_cycle(
    &context, &public, &private, &fresh_commitments,
    &fresh_witnesses, &mut prover_transcript,
)?;
let pending = verify_cycle(
    &context, &public, &fresh_commitments, &proof,
    &mut verifier_transcript,
)?;
assert_eq!(pending, expected);
```

Both functions borrow the incoming state and return a new state. An error therefore leaves the caller's prior public/private state unchanged. A failed operation may consume its transcript session; retry with a new correctly initialized session rather than reusing a partially consumed transcript.

The caller supplies the previously verified state for each cycle. For cycle zero, the coordinator enforces the exact initialized state. It enforces the declared finite horizon and the honest side bound `cycles * Delta`; it has no side-refresh operation.

## Transcript and serialization boundary

The protocol functions use an injected `Transcript` interface and absorb public statements/messages before the corresponding challenge calls. The cycle binds version, parameters, relation descriptor, both keys, cycle number, both prior accumulator states and ordered fresh commitments. The reference binds the full key encodings; an optimized implementation can replace that cost with a precisely specified authenticated key identity.

`ScriptedTranscript` is only a deterministic example/test challenge tape. It is not a hash function, a cryptographic sampler or a Fiat–Shamir transformation. The identical scripted tapes let tests compare the prover's and verifier's absorb/challenge traces. An interactive transport or cryptographic transcript backend remains an integration task.

Message structures are typed Rust values. The shared encoders frame transcript messages canonically, but there is not yet a complete untrusted network-proof decoder. Building that decoder requires exact lengths, resource limits, degree checks and rejection of noncanonical encodings before allocating large vectors.

## Running and extending the backbone

```sh
cargo test --workspace
cargo run -p pgl-cycle --example two_cycles
cargo doc --workspace --no-deps
```

The example uses `q=97`, ring degree `N=4`, two witness ring elements, one fresh input per cycle, and quadratic Boolean ring constraints. Its public matrix is deterministic test data. These are deliberately small reference parameters, not a cryptographic profile.

The immediate implementation work after this reference is: a certified parameter and challenge-set provider; the exact large-modulus arithmetic backend; a concrete interactive or cryptographic transcript backend; checked proof codecs; streamed matrix/witness storage; and scalable polynomial and sumcheck kernels. Extension-field RP needs its own typed representation and protocol specification before it can replace the base-field path.

This deliverable implements protocol computations and their immediate verifier checks. Tests are implementation evidence, not a knowledge-soundness theorem, strong-sampling-set certificate, or production-readiness claim. There is intentionally no decider, acceptance-of-the-original-statements API, recursive proof wrapper or final compression backend.

The word "relaxed" refers to the opening relation obtained in the paper's extraction argument. Honest prover execution still uses bounded integer witnesses. The code does not implement rewinding extractors or replace honest input/output bounds with relaxed extraction bounds.
