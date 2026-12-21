# Earlier cycle benchmark including the Fold output

For a single Fold step with only the incoming accumulator and one fresh
witness at mN = 65,536, see the [standalone benchmark](../fold-inputs/README.md).

[Timing and marginal-cost plots](../../output/pdf/range-overhead.pdf) ·
[Summary](summary.csv) · [Ascending run](trials.csv) · [Descending run](trials-reverse.csv)

## What is measured

Each trial executes one Figure 2 fold with **one fresh witness**. The prover
then runs Figure 5 twice. Both invocations start from the trivial side
accumulator and use the same extended commitment key, incoming main state,
actual folded state and corresponding integer openings.

| Stage | Statement | Reported cost |
|---|---|---|
| `fold` | Incoming relaxed accumulator and one fresh statement | Baseline Fold |
| `rp1` | Incoming and folded accumulators and that fresh witness | Full additional PGL-RP cost |
| `rp0` | Same two accumulators, omitting the fresh witness | Shared cost and both accumulator ranges |
| `fresh` | Paired difference `rp1 - rp0` | Marginal cost of including a fresh witness |

The original fold always uses k = 1. Only the range-proof arity changes.
In particular, the control retains the folded witness produced with the
fresh input, the same bounds and the same 32-block layout. This isolates
the cost of checking the fresh witness within Figure 5. The control includes
shared work such as the digit commitment and the line reduction, so it
cannot identify the standalone cost of the folded accumulator alone.

At m = 64, Fold took a median 326 ms of prover time. Adding the batch
range proof cost a further 3.852 s, of which validation and the first
message together accounted for a median 96.5%. The median sumcheck took
78.1 ms. The incremental sumcheck time attributable to one fresh witness
was 8.67 ms (interquartile range 8.54 to 9.46 ms). The corresponding
increment for the entire range prover is much noisier, with a median of
45.3 ms and an interquartile range from -43.6 to 58.4 ms.

The workload is the [Fold example's multiplication chain](../../crates/pgl-fold/examples/support/mod.rs),
with m ring elements, m - 1 sparse R1CS constraints and N = 64 coefficients
per ring element. It uses a dense relaxed incoming witness and a ternary
monomial fresh witness. Profile 0 sets the 70-bit prime Q70, rank 37,
γ = 995,184 and γ′ = 47,768,881. The tested widths are 4, 8, 16, 32 and 64.
The largest width gives 4,096 coefficients per witness, 2,048 ring elements
in the extension and 17 sumcheck rounds. These are scaled workloads.

## Timing and byte accounting

- The prover times are the wall-clock phase totals of the two profilers.
  They include input validation, arithmetic, interaction with the live
  challenge source, public-context encoding and transcript recording.
  The last timestamp precedes destruction of remaining scratch buffers.
  Columns ending in `online_ms` subtract the respective input validation.
- Range input validation checks all openings, including the zero side
  opening under the extended key. The first message includes packing,
  computing the digit commitment, old evaluations, public-context encoding
  and message absorption. Sumcheck includes table construction and all
  rounds. The update covers terminal evaluations, folding and the line check.
- Verifier times measure public verification by replay, including key
  validation, full context encoding and event logging. The reference encodes
  the dense key again on each invocation. At m = 64 the raw extension key
  alone is 74 MiB. This work affects verifier time and does not count as
  prover communication.
- Setup, instance preparation, sampler construction, replay construction,
  event-log comparison, independent output-opening checks and printing are
  outside the timers. Every recorded trial passed the Fold equation and
  opening checks, both transcript replays for PGL-RP, and both side-opening
  checks. The experiment excludes bootstrapping and a final argument.
- `message_bytes` counts the actual encoded prover payloads. Fold sends F
  and K. PGL-RP sends the first message, all five-coefficient rounds, the
  terminal message and the full line polynomial. Counts exclude key,
  public inputs and commitments, side state, verifier challenges and outer
  event framing. The extra fresh input adds two ring evaluations, each
  encoded as 8 + 64 × 16 bytes, for 2,064 additional bytes. The base-field
  Figure 5 implementation uses a different encoding and challenge field
  from the estimates in Table 3.

## Sampling and aggregation

Each run samples a new key at each width with OS randomness. Fold uses the
configured CRT-field and short challenges. Figure 5 uses fresh independent
base-field and bounded-ball challenges. See [challenge domains](../../docs/challenges.md).
The benchmark alternates the order of the two Figure 5 calls. Each width
has one fully checked warm-up per key (trial zero) and six measured pairs
per key. The second run reverses the order of widths and uses independent
keys. Both runs are retained in full.

The summary pools 12 measured pairs per width and reports medians. For each
trial the script computes the total as `fold + rp1`, the total-cost factor
as `(fold + rp1) / fold`, and the fresh increment as `rp1 - rp0` before
taking medians. The figure stacks component medians. Medians do not in
general commute with addition or subtraction. The quartiles use linear
interpolation at positions 0.25(n - 1) and 0.75(n - 1). They describe
sample variability. No outliers were discarded. Differences between
similar runtimes can be noisy, particularly for verifier replay.

## Reproduction

The runs used an Apple M4 Pro, 48 GiB RAM, macOS 26.6.2 arm64 and Rust
1.95.0 with the default Cargo release profile. The implementation uses one
proving thread. The rendering script requires Python 3, ReportLab and
Poppler's `pdftoppm`. Reproduce in a new directory from the workspace root.

```sh
cargo build --locked --release -p pgl-range --example figure5_overhead
mkdir -p tmp/range-reproduction
target/release/examples/figure5_overhead 6 4 8 16 32 64 > tmp/range-reproduction/trials.csv
target/release/examples/figure5_overhead 6 64 32 16 8 4 > tmp/range-reproduction/trials-reverse.csv
python3 scripts/plot_range_overhead.py --input tmp/range-reproduction/trials.csv tmp/range-reproduction/trials-reverse.csv --out tmp/range-reproduction
```

To regenerate the figures from the recorded measurements, run
`python3 scripts/plot_range_overhead.py` without arguments. The script checks
the order and completeness of each trial, phase sums and the encoded length
of every range proof before writing the summary and figures. The
[checksums](SHA256SUMS) cover the benchmark's Rust sources, manifests, plotting
script and CSV files. Run `shasum -a 256 -c benchmarks/range/SHA256SUMS`
from the workspace root to verify them.

The [source snapshot](source-snapshot/crates/pgl-range/src) preserves the
six range-proof modules used for these measurements before the standalone
variant was added. The checksum list points to these copies with the original
digests. For an exact rebuild, use those modules in a separate workspace copy.
