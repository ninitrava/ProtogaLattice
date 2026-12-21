# ProtogaLattice folding and batched range proofs

This Rust workspace implements relaxed folding (Figure 2) and the batched
range proof PGL-RP (Appendix C.2, Figure 5) of ProtogaLattice v4.

- `pgl-core` provides exact 70/74-bit arithmetic, all twelve Section 6.1
  parameter profiles, commitments, challenge sampling and multilinear extensions.
- `pgl-fold` folds an incoming accumulator and fresh statements. The R1CS
  example uses sparse matrices and a multiplication circuit compiler.
- `pgl-range` checks the incoming accumulator and the ternarity of the fresh
  witnesses in one sumcheck. The cycle variant also checks the intermediate
  folded witness. Both variants update a separate range-proof accumulator.

The single-step benchmark measures a batched range proof for **Fold inputs
only** at 65,536 coefficients per input. The batch includes one incoming
accumulator and either one or three fresh witnesses.

| Fresh witnesses | Modulus bits | Commitment rank | Results |
|---:|---:|---:|---|
| 1 | 70 | 37 | [Plot](output/pdf/fold-inputs-65536.pdf) · [Measurements](benchmarks/fold-inputs/README.md) |
| 3 | 74 | 54 | [Plot](output/pdf/fold-inputs-65536-k3.pdf) · [Measurements](benchmarks/fold-inputs/k3/README.md) |

Run both protocols with live verifier randomness and check both output openings
on a scaled R1CS example.

```sh
cargo run --release -p pgl-range --example figure5 -- --profile 2 --width 4
```

The example uses Figure 5's base-field challenges. Section 6.1 lists an
extension degree of two for its estimates. The implementation is variable-time
and interactive. Both verifiers return **pending accumulators**. The workspace
does not implement Figure 3 bootstrapping, Fiat–Shamir or a final argument.

## Validation

```sh
cargo test --workspace
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
```

- [Figure 2 folding](docs/figure2.md)
- [Figure 5 range proof and integration](docs/figure5.md)
- [Parameters and source provenance](docs/parameters.md)
- [Challenge domains and exact sampling](docs/challenges.md)
- [Benchmark scope and results](benchmarks/README.md)
- [Earlier cycle benchmark including the Fold output](benchmarks/range/README.md)
- [Validation record](docs/validation.md)
- [R1CS adapter](crates/pgl-core/src/r1cs.rs)
- [Fold prover](crates/pgl-fold/src/prover.rs) and [verifier](crates/pgl-fold/src/verifier.rs)
- [Range prover](crates/pgl-range/src/prover.rs) and [verifier](crates/pgl-range/src/lib.rs)

## Figure 2 benchmark

Run the standalone folding benchmark with live uniform challenges and an OS-random key.

```sh
cargo run --release -p pgl-fold --example figure2_r1cs -- --profile 2 --width 256 --repetitions 3
```

`--width` is the actual number of ring witness elements. The profile's nominal
paper dimension is reported separately. See the benchmark report for sizes
that could not be run and the exact timing boundaries.

