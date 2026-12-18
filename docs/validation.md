# Validation record

Final validation on the recorded Apple M4 Pro / Rust 1.95.0 environment:

| Check | Result | Evidence |
|---|---|---|
| `cargo test --workspace` | 42 passed, 0 failed | [Debug log](../benchmarks/validation-debug.log) |
| `cargo test --workspace --release` | 42 passed, 0 failed | [Release log](../benchmarks/validation-release.log) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed | [Clippy log](../benchmarks/validation-clippy.log) |
| `cargo fmt --all -- --check` | Passed | Final command exit status 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps` | Passed | [Documentation log](../benchmarks/validation-doc.log) |
| Live benchmark validation | 72 measured trials and 24 warm-ups completed | [Results and raw evidence](../benchmarks/README.md) |

The test suites contain 4 CRT tests, 2 paper-profile tests, 6 sparse-R1CS tests,
10 inherited primitive tests, 4 exact-sampling tests, 4 wide-arithmetic tests,
6 inherited folding tests, 4 paper-modulus folding tests, and 2 configured-sampler
folding tests.

Full-size profiles were checked for memory feasibility without allocating their
keys. They were not executed; no runtime estimate was extrapolated. All measured
trials use the source snapshot recorded in the benchmark manifest. Subsequent
source edits corrected documentation comments only; measured versions were
archived and all executable lines were checked to be unchanged. The additional
configured-sampler regression tests were run in both debug and release builds.

The supplied PDF retained SHA-256
`4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`.
The original repository's working-tree status remained clean. Changes are
delivered in the current `PGL-Implem` workspace; no commit or pull request was
created.

Passing these checks establishes the reported implementation evidence. It does
not establish a new knowledge-soundness theorem, zero knowledge, or certification
of the 70-bit small-challenge set.
