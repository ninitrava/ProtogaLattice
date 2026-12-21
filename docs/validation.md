# Validation record

## Figures 2 and 5

The workspace passed all 59 tests in both debug and release builds with
Rust 1.95.0. Formatting, Clippy on all targets and rustdoc passed with
warnings denied for Clippy and rustdoc. Reproduce the checks with

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo test --locked --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --no-deps
```

The 17 tests for [Figure 5 and the standalone proof](figure5.md) include a direct Boolean-sum
comparison at five distinct field points for every degree-four round on a
small two-witness batch. They cover the empty fresh batch, two successive
side updates, the coefficient-to-ring MLE identity, malformed messages,
both line endpoints and the distinction between immediate and deferred checks.

The standalone tests independently evaluate the sumcheck without the folded
witness and check the integer update. They reject extra folded evaluations
in the standalone proof and missing ones in the cycle proof. The layout
test covers the key dimensions and growth bounds for k = 1, 2, 3. The
single-step benchmarks for [k = 1](../benchmarks/fold-inputs/README.md)
and [k = 3](../benchmarks/fold-inputs/k3/README.md) check both transcript
replays, the Fold output and the updated side opening at 65,536 coefficients
per input.

The [integration tests](../crates/pgl-range/tests/paper_range.rs) derive the
full layouts of all twelve profiles. They execute Figures 2 and 5 at m = 2
for k = 1, 2, 3 with deterministic test randomness. Separate live runs of
`figure5` at m = 4 used OS randomness, N = 64 and 13 sumcheck rounds.
All three runs checked both transcript replays, the Figure 2 output equation,
and the side commitment, evaluation and norm.

| Profile | k | q bits | Rank | Extended width |
|---|---|---|---|---|
| 0 | 1 | 70 | 37 | 128 |
| 1 | 2 | 70 | 38 | 128 |
| 2 | 3 | 74 | 54 | 128 |

These are functional checks at reduced widths. The reported Figure 2
benchmark timings below exclude the range proof.

## Earlier Figure 2 benchmark snapshot

The following logs were recorded on the Apple M4 Pro with Rust 1.95.0 before
the addition of Figure 5.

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
