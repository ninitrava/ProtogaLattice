# ProtogaLattice Figure 2

Standalone Rust reference implementation of the relaxed folding backbone in
Figure 2, page 17, of the supplied ProtogaLattice v4 manuscript. This workspace
contains `pgl-core` and `pgl-fold`; it does not integrate bootstrapping or a range
proof.

The starting repository already contained a working small-parameter folding
implementation in `crates/pgl-fold`, rather than an empty placeholder. This
workspace extends that implementation with exact 70/74-bit arithmetic, all
twelve Section 6.1 parameter profiles, a sparse R1CS adapter, a multiplication
circuit compiler, and separate validation/folding timing scopes.

```sh
cargo test --workspace
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
```

The prover and verifier return a **pending accumulator**. The verifier performs
Figure 2's immediate checks; a successful call is not a terminal proof of the
original statements. The implementation is variable-time reference code.

- [Protocol and architecture](docs/figure2.md)
- [Parameters and source provenance](docs/parameters.md)
- [Challenge domains and exact sampling](docs/challenges.md)
- [Benchmark scope and results](benchmarks/README.md)
- [Validation record](docs/validation.md)
- [R1CS adapter](crates/pgl-core/src/r1cs.rs)
- [Prover](crates/pgl-fold/src/prover.rs) and [verifier](crates/pgl-fold/src/verifier.rs)

The supplied PDF and the original repository's source files are unchanged.

Run a measured R1CS example with live uniform challenges and OS-random key:

```sh
cargo run --release -p pgl-fold --example figure2_r1cs -- --profile 2 --width 256 --repetitions 3
```

`--width` is the actual number of ring witness elements. The profile's nominal
paper dimension is reported separately. See the benchmark report for sizes
that could not be run and the exact timing boundaries.

