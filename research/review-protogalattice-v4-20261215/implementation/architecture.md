# ProtogaLattice v4: implementation architecture

This architecture implements the [protocol specification](specification.md) in stages. The deliverable is an implementation design, not an implemented prover or a security certification. The immediate useful target is an exact reference implementation of Fold, Boot and the base-field range proof, followed by an independently coded terminal decider. The incomplete concrete profile, extension-field range proof, application adapter and final compression are explicit integration boundaries.

## Modules and data flow

```mermaid
flowchart TD
  M[Parameter manifest and certificates] --> V[Parameter validator]
  V --> P[Validated research profile]
  R[Ring-native relation descriptor] --> C[Cycle coordinator]
  P --> C
  S[Incoming public and private state] --> C
  F[Ordered fresh commitments and witnesses] --> C
  C --> FL[PGL-Fold]
  FL --> I[Intermediate accumulator]
  I --> BO[PGL-Boot]
  BO --> N[Next main accumulator]
  S --> RP[PGL-RP]
  F --> RP
  I --> RP
  N --> RP
  RP --> SN[Next side accumulator]
  N --> O[Pending accumulator state]
  SN --> O
  O --> D[Terminal decider]
  W[Main and side terminal openings] --> D
  D --> A[Accepted ring-relation statement]
  O -. extension boundary .-> Z[Separate final argument backend]
```

The edge from the next main accumulator to PGL-RP binds the preceding Boot transcript; the range statement itself covers the incoming main witness, the intermediate Fold witness and the fresh witnesses. Both final accumulator relations must be discharged. The diagram does not describe IVC: a state-transition adapter and authenticated public-input normalization are additional requirements.

Recommended project layout:

| Module | Responsibility | Trusted boundary |
|---|---|---|
| `pgl_params` | Parse manifest; exact bound arithmetic; prime, factorization, sampler and horizon certificates; security report linkage | A complete validated profile is required before proving or verification |
| `pgl_arith_ref` | Arbitrary-precision `Fq`, negacyclic convolution, integer ring operations and exact norms | Reference semantics for all optimized implementations |
| `pgl_arith` | Fixed-limb field arithmetic, optional partial NTT/CRT, vector kernels | Differential equivalence to reference; checked overflow bounds |
| `pgl_relation` | Versioned ring-native polynomial map, row order, weighted evaluation, affine substitution | The authenticated relation digest fixes every coefficient and index |
| `pgl_commit` | Matrix provider, shared prefix `A`, extended key `Ahat`, streamed multiplication | Generation descriptor and matrix prefix equality are binding context |
| `pgl_poly` | Sparse multivariate polynomials, bounded-degree quotient division and evaluation | Preserve the `i<=j` ideal orientation and total-degree bounds |
| `pgl_transcript` | Typed absorb/challenge events, exact samplers, domain separation | No omitted inputs, challenge-dependent messages or implicit retries |
| `pgl_codec` | Canonical fixed-width residues, counts, degree-bounded polynomial arrays | Reject malformed lengths and encodings before allocation |
| `pgl_fold` | Figure 2 prover, verifier and witness update | Outputs a deferred accumulator statement |
| `pgl_boot` | Signed digit decomposition and Figure 3 | Checks commitments and nonlinear error recomposition before challenge |
| `pgl_range` | Exact-sum ternary gadgets, coefficient MLE/sumcheck, additive side update and line check | Base-field protocol first; extension version disabled |
| `pgl_cycle` | Fold–Boot–RP order, transactionality, counters and persistent state | Prevents transcript/state splicing and horizon overrun |
| `pgl_decider` | Independent verifier of disclosed final main and side openings | No dependency on prover caches or untrusted derived flags |
| `pgl_tests` | Exact and malicious fixtures, native/reference differential tests | Tests establish implementation behavior, not a security theorem |
| `pgl_bench` | Reproducible phase timings and serialized-byte accounting | Reports only implemented paths with terminal verification |

Rust is a proposed host language, with a Python/Sage reference oracle and optional C/assembly arithmetic kernels behind a narrow, tested interface. No implementation repository, library version, audited dependency or platform support is claimed by this design. Pin those choices in a lockfile during implementation. Protocol logic should remain independent of vectorization and matrix storage backends.

## Arithmetic plan

The paper's 70-bit and 74-bit primes exceed one 64-bit limb. Store base-field residues in two 64-bit limbs with a fixed-width multiplication/reduction routine. A product can require 148 bits; multiplying two `u128` values and truncating to `u128` is incorrect. Use a proved multi-limb or 256-bit intermediate path and differential tests against arbitrary precision. Multiplication and lazy addition limits must be explicit, including the factor from summing 64 products in a negacyclic coefficient.

Start with direct convolution for `N=64`, reduce correctly at every prescribed point, and optimize only after profiling. The `d'=16` parameter describes 16 degree-four CRT factors. A conventional length-64 negacyclic NTT over `Fq` requires a primitive 128th root and is incompatible with the supplied `q=33 (mod 64)` condition. A partial transform over degree-four factors, or a separately justified transform over an extension, is the appropriate optimization boundary. Preserve coefficient order, ring multiplication and inverse normalization exactly.

Separate `IntegerRingPolynomial`, `CenteredResiduePolynomial`, `FieldElement` and `RingElement` types. An integer bound check must never silently reduce modulo `q`; a modular equality check must never rely on host integer equality. Maintain checked conversions between these types.

## Matrix generation and storage

The mathematical setup samples a uniform `Ahat`; `A` is its first `m` columns. A fully materialized key is impractical at the large witness profiles. Two supported research key providers are (a) an externally generated matrix stream with a fixed authenticated descriptor, and (b) a domain-separated seeded XOF matrix generator. The second is an engineering instantiation of the random-matrix setup and adds a pseudorandomness/random-oracle assumption; record that assumption rather than calling a short seed literally uniform matrix storage.

For a seeded provider, derive each coefficient from the key seed, parameter digest, row index, column index and coefficient index, using the specified rejection sampler modulo `q`. Choose either column-major or tiled generation and specify it in the key format. A physical cache may change; the mathematical entry function may not. Generate `A` through the same provider as the prefix of `Ahat`, not through a second seed or a different domain label.

Stream matrix tiles through commitment multiplication, retaining only an output accumulator of `kappa` ring elements and a bounded tile cache. Do not retain both coefficient and transform forms of the entire key. Verify seeded streams against known-answer tests and prefix-equality tests.

## Working-set accounting

These are analytical storage counts, not measured peak memory or runtime. Let the witness contain `mN` scalar coefficients and `h=5`. Then the extended side witness has `32*mN` coefficients. The side witness becomes a sum of ring products over cycles; it cannot generally stay ternary or be stored in a two-bit digit format.

| Object and representation | `mN=2^27` | `mN=2^30` |
|---|---:|---:|
| One main vector, 16 bytes/coefficient | 2 GiB | 16 GiB |
| One side vector, 16 bytes/coefficient | 64 GiB | 512 GiB |
| One side vector, 8 bytes/coefficient, only if its integer bound fits | 32 GiB | 256 GiB |
| Packed ternary digits, theoretical 2 bits/coefficient for the extended vector | 1 GiB | 8 GiB |
| Dense `Ahat`, `kappa=54`, 16 bytes/coefficient | 3.375 TiB | 27 TiB |

Additional memory includes fresh witnesses, the intermediate witness, bootstrap digits, relation coefficients, MLE tables and transcript buffers. A small communication figure does not imply a small prover working set. The actual side-witness coefficient width must follow the configured horizon and norm bound; the 8-byte row is conditional.

Use a tiled witness store with sequential iteration, temporary disk-backed arrays and an explicit resource budget. The reference mode may operate entirely in memory for toy dimensions. Large mode needs streaming passes for commitment multiplication, line-polynomial evaluation and sumcheck. A naive MLE implementation retaining all table levels simultaneously is excluded from the large-mode design. Sumcheck can fold coefficient tables in place, or use recomputation/external storage with recorded I/O; relation-specific optimizations must preserve the identical polynomial.

The line polynomial `G(X)=MLE(v,(1-X)r_0+Xr_1)` can be accumulated from streamed blocks, but straightforward per-entry polynomial expansion costs `O(mhat*ellhat^2)` ring operations. Optimize with a specified product-tree or block method only after the reference path is correct. There is no performance claim in this design.

## Security boundaries

| Property | Version 1 commitment |
|---|---|
| Completeness of implemented algebra | Validate with exact references and honest boundary cases |
| Tight terminal norm checks | Enforce in the independent opening decider |
| Knowledge soundness | Conditional on the manuscript's repaired and quantitatively complete reductions, correct profiles, and MSIS assumptions |
| 128-bit concrete protocol security | Blocked by challenge/error-budget and incomplete profile issues documented in the review |
| Zero knowledge | Not supplied by deterministic commitments or opening decider |
| Unbounded depth | Not supplied; reject beyond configured finite horizon |
| Arbitrary R1CS/CCS public-input semantics | Requires a separately specified arithmetization and binding adapter |
| IVC | Requires initialization, transition, state-continuity and recursive-verifier relations |
| Succinct final proof | Requires an actual final argument proving both terminal relations |
| Post-quantum end-to-end claim | Requires all layers and the chosen Fiat–Shamir transformation in an appropriate model |

Secret-dependent loops and memory accesses require analysis for digit decomposition, polynomial expansion, norm checks and sparse witness handling. Parameter/circuit structure may be public; witness values are not. Fixed-size arithmetic should be constant-time where practical. The reference oracle is explicitly not a constant-time implementation. Do not claim constant-time behavior from the language alone. Use cryptographic randomness for any future hiding layer, and do not log secret witnesses or deterministic secret seeds.

## Phased delivery and exit criteria

1. **Specification and parameter freeze.** Deliver fully populated toy profiles, exact encodings, matrix/challenge generators and proof-of-domain certificates. Large paper profiles remain disabled until exact primes, distributions, per-row norms and quantitative errors are supplied. Exit: manifest validation and source/equation mapping reviewed.
2. **Arithmetic and algebra reference.** Implement direct ring multiplication, gadgets, quotient identities, Fold and Boot for small instances over actual cyclotomic quotients. Exit: exact identities, boundary norms and targeted false-input cases agree with the reference oracle.
3. **Base-field range proof and terminal decider.** Implement all Figure 5 messages, terminal MLE authentication and finite-depth state. Exit: end-to-end serialized proof verification from public data, then main and side opening checks, including invalid intermediate cases.
4. **Transcript and protocol hardening.** Add deterministic research Fiat–Shamir mode, parser limits and context binding. Exit: byte-for-byte prover/verifier trace fixtures and adversarial mutation tests. Record the security theorem as unresolved unless supplied.
5. **Optimized arithmetic and streaming.** Replace one kernel at a time; introduce seeded matrix streaming, bounded caches and external-memory witness storage. Exit: differential correctness and resource accounting on representative workloads, without changing the relation.
6. **Optional composition work.** Specify the extension-field RP variant, public-input adapter, side refresh, IVC or final proof individually. Each changes the protocol/parameter version and requires its own theorem and tests; none is silently enabled by a feature flag.

## Measurement contract

Report hardware, OS, compiler, dependency and code commits, profile digest, threads, acceleration, repetitions and peak-memory method. Separate parameter/key generation, witness generation, commitments, Fold, Boot, RP, parsing, final-decider checks and any final argument. Report fresh commitment bytes, cycle proof bytes, main instance, side instance, matrix seed/key, terminal openings and transport separately.

The paper uses bit-packed ring sizes. With `L=ceil(log2 q)`, one ring element occupies `N*L/8` bytes under exact bit packing. Fold sends `t + k(k+1)/2 * binom(k+d-2,d-2)` ring elements. For `k_boot=2`, the optimized Boot encoding sends `kappa+1+3*binom(d,d-2)` ring elements, omitting reconstructible `T_0,E_0`. These explain the Fold/Boot columns checked in [communication checks](../source/communication-checks.json). The first specification's byte-aligned coefficients and full Boot message intentionally have different sizes. RP counts and full Table 3 totals are not independently validated by these formulas, particularly while the extension-field representation remains unsettled.
