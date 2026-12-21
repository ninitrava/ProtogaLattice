# Range-proof overhead for a single Fold step with k = 3

[Plot](../../../output/pdf/fold-inputs-65536-k3.pdf) · [Raw trials](trials.csv) ·
[Summary](summary.csv) · [Rust benchmark](../../../crates/pgl-range/examples/fold_input_overhead.rs)

One invocation checks **one incoming accumulator and three fresh witnesses**.
Each has m = 1,024 ring elements of degree N = 64, or 65,536 coefficients.
The [Fold fixture](../../../crates/pgl-fold/examples/support/mod.rs) uses a
multiplication chain with 1,023 sparse ring R1CS constraints, a dense relaxed
witness and three ternary monomial witnesses. Profile 2 uses Q74 and rank 54.

| Median over three measured trials | Fold | Additional range proof | Combined | Combined / Fold |
|---|---:|---:|---:|---:|
| Prover excluding input validation | 4.304 s | 23.679 s | 28.091 s | 6.48× |
| Public verifier replay | 76.9 ms | 796.0 ms | 872.9 ms | 11.84× |
| Encoded prover messages | 16,816 B | 84,376 B | 101,192 B | 6.02× |

We compute totals and ratios within each trial and then take medians.
For example, the three paired prover totals are 28.124 s, 27.867 s and
28.091 s. Their median differs from the sum of the component medians.
Dividing each batch cost by three gives an amortized 7.893 s for range
proving and 9.364 s for Fold plus range proving per fresh witness.
These averages include the cost of the incoming accumulator.

The median first-message time is 22.282 s, with a median share of 94.5%
of range proving. The sumcheck takes 0.878 s and the side update takes
0.425 s. All four executions passed the checks described below.

## What the proof covers

The [standalone construction](../../../docs/figure5.md) checks the incoming
witness against γ = 995,184 and all three fresh witnesses for ternarity in
one 20-round sumcheck. The 14 balanced ternary limbs occupy 16 padded blocks
of 1,024 ring elements. Five short challenges combine the packed digits,
incoming witness and three fresh witnesses with the previous side opening.
Each trial starts with the zero side opening. The folded output stays local
to the Fold benchmark and never enters the range proof.

## Accounting

- The benchmark times a single thread on an Apple M4 Pro with 48 GiB RAM,
  macOS 26.6.2 arm64 and Rust 1.95.0 in the default Cargo release profile.
  One key and the same inputs are used throughout, with independent
  verifier challenges. Trial zero is a fully checked warm-up.
- Prover time excludes input validation for both protocols. Fold uses the
  `folding` phase. Range proving includes the first message, sumcheck and
  side update. The first message includes ternary decomposition, the digit
  commitment, evaluations and public-context encoding. The raw CSV records
  input validation separately.
- Verifier replay includes key validation and encoding the public context.
  The dense extension key contains 864 MiB of raw coefficients. Setup,
  sampler and replay construction, transcript comparisons and independent
  output checks are outside the plotted times. The benchmark checks the
  Fold output equation, opening and norm, both transcript replays, and
  the side commitment, evaluation and norm.
- The interactive range proof encodes 80 ring elements, comprising 54
  commitment entries, five old evaluations, six new evaluations and 15
  coefficients of the line polynomial. Including seven length prefixes and
  20 five-coefficient sumcheck messages gives
  80 × 1,032 + 7 × 8 + 20 × 88 = 84,376 bytes. Fold sends ten coefficients
  of F and six constant quotients for 16,816 bytes. Counts exclude input
  commitments, public inputs, the key, side state, challenges and transcript
  framing. Bootstrapping and a final argument are outside this experiment.

The [k = 1 experiment](../README.md) uses the same dimensions and timing
convention with a 70-bit modulus and rank 37. The change in batch size
coincides with a change in parameters. The 21,672 additional bytes of
range-proof communication comprise 17 extra commitment entries and four
extra ring evaluations.

## Reproduction

Run from the workspace root with Python 3, ReportLab and Poppler's
`pdftoppm` available.

```sh
cargo build --locked --release -p pgl-range --example fold_input_overhead
mkdir -p tmp/fold-inputs-k3-reproduction
target/release/examples/fold_input_overhead --k 3 > tmp/fold-inputs-k3-reproduction/trials.csv
python3 scripts/plot_fold_inputs.py --input tmp/fold-inputs-k3-reproduction/trials.csv --out tmp/fold-inputs-k3-reproduction
```

To replot the recorded data and check the measured sources, manifests,
plotting script and CSV files, run

```sh
python3 scripts/plot_fold_inputs.py --input benchmarks/fold-inputs/k3/trials.csv
shasum -a 256 -c benchmarks/fold-inputs/k3/SHA256SUMS
```
