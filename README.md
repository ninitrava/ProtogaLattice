# ProtogaLattice v4 — Rust folding backbone

A modular Rust reference for **Relaxed Folding**, **Relaxed Bootstrapping**, and the **Folding Range Proof**, composed into a complete Fold–Boot–Range cycle.

This implementation follows only the supplied ProtogaLattice v4 manuscript and the architecture/specification produced in this chat. It returns pending main and range accumulators. No decider or final argument backend is included.

## Run

```sh
cargo test --workspace
cargo run -p pgl-cycle --example two_cycles
cargo doc --workspace --no-deps
```

The example performs two cycles with independent prover/verifier paths and matching transcript traces. The reference uses small prime moduli, checked integer arithmetic, a deterministic fixture key and scripted interactive challenges. It is a starting implementation, not a secure parameter profile or a Fiat–Shamir implementation.

## Structure

| Crate | Responsibility |
|---|---|
| [pgl-core](crates/pgl-core/src/lib.rs) | Ring/integer arithmetic, commitments, polynomial relations, MLEs, parameters and transcript interface |
| [pgl-fold](crates/pgl-fold/src/lib.rs) | Figure 2: rerandomization, quotient ideal and relaxed folding |
| [pgl-boot](crates/pgl-boot/src/lib.rs) | Figure 3: signed digit decomposition, recomposition and relaxed bootstrapping |
| [pgl-range](crates/pgl-range/src/lib.rs) | Figure 5: exact ternary gadgets, sumcheck, line checks and side accumulation |
| [pgl-cycle](crates/pgl-cycle/src/lib.rs) | Proposition 1: public context, initialization, cycle coordination and finite horizon |

Start with the [implementation guide](docs/implementation-backbone.md), the [shared API contracts](docs/rust-api.md), and the [two-cycle example](crates/pgl-cycle/examples/two_cycles.rs).

The [validation record](docs/validation.md) reports 29 passing Rust tests and the two-cycle reference run.

The original [protocol specification](research/review-protogalattice-v4-20261215/implementation/specification.md), [architecture](research/review-protogalattice-v4-20261215/implementation/architecture.md), and [test plan](research/review-protogalattice-v4-20261215/implementation/test-plan.md) remain available as dated design records. The Rust backbone has the narrower folding-only scope described above.

## Reference boundary

The modular field backend currently supports prime q below 2^31; witness arithmetic uses checked i128 coefficients. The paper's 70/74-bit profiles need a separate arithmetic backend. The reference uses dense matrices, sparse symbolic polynomials and a small-cube sumcheck; it is not optimized for the paper's large workloads.

Remaining integration work includes a certified strong sampling set, cryptographic setup/challenge generation, a specified interactive or cryptographic transcript backend, untrusted-proof codecs, large-modulus arithmetic and streaming storage. No concrete security or zero-knowledge claim is made by this prototype.

## Source version and earlier evidence

The source is the 35-page `ProtogaLattice_v4 (1).pdf`, SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`. See the [source identity](research/review-protogalattice-v4-20261215/source/README.md).

Earlier research artifacts are retained under `research/`; they are not Rust dependencies. To rerun their Python checks, use `python3 scripts/check.py`. The recorded parameter audit is unchanged; no new estimator run is claimed for this reference implementation.
