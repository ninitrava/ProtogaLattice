# Range-proof overhead for a single Fold step with k = 1

[Plot](../../output/pdf/fold-inputs-65536.pdf) · [Raw trials](trials.csv) ·
[Summary](summary.csv) · [Rust benchmark](../../crates/pgl-range/examples/fold_input_overhead.rs)

The [k = 3 benchmark](k3/README.md) uses the same witness width and timing
convention with the 74-bit modulus and rank 54.

The batch contains **only the incoming relaxed accumulator and one fresh
witness**. Both use m = 1,024 ring elements with N = 64 coefficients each.
The [Fold fixture](../../crates/pgl-fold/examples/support/mod.rs) is a
multiplication chain with 1,023 sparse ring R1CS constraints, a dense incoming
witness and a ternary monomial fresh witness. Profile 0 uses k = 1, the
70-bit prime Q70 and commitment rank 37.

| Median over three measured trials | Fold | Additional range proof | Combined | Combined / Fold |
|---|---:|---:|---:|---:|
| Prover excluding input validation | 3.405 s | 15.291 s | 18.695 s | 5.49× |
| Public verifier replay | 58.4 ms | 617.3 ms | 675.7 ms | 11.56× |
| Encoded prover messages | 11,400 B | 62,704 B | 74,104 B | 6.50× |

Trial zero was a fully checked warm-up. Trials 1–3 used the same randomly
generated key and inputs, with independent verifier challenges. Each trial
started from the zero range-proof accumulator. We added the two timings
and computed the ratio within each trial before taking medians. Consequently,
the displayed component medians need not sum to the combined median.
The Fold median is within 0.3% of the [earlier six-trial median](../measured/pooled-largest.csv)
of 3.395 s under the same timing convention. The new plot uses only the
three paired trials.

## What the proof covers

Following Appendix C and Definition 7, the prover checks the incoming
coefficient bound γ = 995,184 and fresh ternarity in a single sumcheck.
The Fold output never enters the range prover or verifier. The 14 balanced
ternary limbs of the incoming witness occupy 16 padded blocks. The extended
width is 16,384 ring elements, giving 20 sumcheck rounds. The update uses
three short challenges, for the digit vector, incoming witness and fresh
witness. See the [standalone construction](../../docs/figure5.md).

## Timing and communication

- The Fold timer is `ProverTimings::folding`. The range timer adds the first
  message, sumcheck and side update. The first message takes a median
  14.288 s (93.5% of the range prover time). This phase includes digit
  decomposition, the extended commitment, evaluations and transcript
  encoding. The median sumcheck and side update take 0.622 s and 0.377 s.
- Both provers perform input validation separately. The raw CSV records
  those times, including validation of the initial side opening. Setup,
  sampler construction, replay construction, transcript comparisons and
  independent output checks lie outside the plotted times. All four
  runs passed both transcript replays, the Fold equation and opening
  checks, and the updated side commitment, evaluation and norm checks.
- Public verifier replay includes key validation and encoding the public
  context. The dense extension key contains 592 MiB of raw coefficients.
  The reference implementation encodes this key on each invocation.
- The interactive range proof uses base-field scalars and full polynomial
  coefficients. The 59 ring elements comprise 37 commitment entries, three
  old evaluations, four new evaluations and 15 line coefficients. Each ring
  element uses 8 + 64 × 16 bytes. Seven additional length prefixes and 20
  sumcheck messages give 59 × 1,032 + 7 × 8 + 20 × 88 = 62,704 bytes.
  Fold sends the coefficients of F and the quotient polynomials. Counts
  exclude public inputs, input commitments, the key, side state, verifier
  challenges and transcript framing. Bootstrapping and a final argument
  are outside this experiment.

## Reproduction

The benchmark used one thread on an Apple M4 Pro with 48 GiB RAM,
macOS 26.6.2 arm64 and Rust 1.95.0 in the default release profile.
Run from the workspace root with Python 3, ReportLab and Poppler's
`pdftoppm` available.

```sh
cargo build --locked --release -p pgl-range --example fold_input_overhead
mkdir -p tmp/fold-inputs-reproduction
target/release/examples/fold_input_overhead > tmp/fold-inputs-reproduction/trials.csv
python3 scripts/plot_fold_inputs.py --input tmp/fold-inputs-reproduction/trials.csv --out tmp/fold-inputs-reproduction
```

Run `python3 scripts/plot_fold_inputs.py` to regenerate the plot and summary
from the recorded data. Run `shasum -a 256 -c benchmarks/fold-inputs/SHA256SUMS`
to check the measured sources, manifests, plotting script and CSV files.
The [source snapshot](source-snapshot) preserves the original k = 1 harness
and plotter. The current harness records an additional `k` column and
defaults to one fresh witness. Both CSV formats produce the same k = 1 plot.
