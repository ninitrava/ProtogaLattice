#!/usr/bin/env python3
"""Render completed local measurements without fitting or extrapolating."""
import csv
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "benchmarks"
manifest = json.loads((OUT / "measured/manifest.json").read_text())
if manifest["status"] != "completed":
    raise SystemExit("The measured run has not completed.")
rows = list(csv.DictReader((OUT / "measured/summary.csv").open()))
largest = max(int(r["m"]) for r in rows)
trials = list(csv.DictReader((OUT / "measured/trials.csv").open()))
pooled = []
pooled_lines = ["| k | Runs | Validation (s) | Folding (s) | Total phases (s) |",
                "|---:|---:|---:|---:|---:|"]
for k in range(1, 4):
    group = [r for r in trials if int(r["m"]) == largest and int(r["k"]) == k]
    record = {"k": k, "m": largest, "n": largest-1, "runs": len(group)}
    for metric in ["input_validation_s", "folding_s", "total_prover_s"]:
        record[metric] = statistics.median(float(r[metric]) for r in group)
    pooled.append(record)
    pooled_lines.append(f"| {k} | {len(group)} | {record['input_validation_s']:.3f} | {record['folding_s']:.3f} | {record['total_prover_s']:.3f} |")
with (OUT / "measured/pooled-largest.csv").open("w", newline="") as handle:
    writer = csv.DictWriter(handle, fieldnames=list(pooled[0]))
    writer.writeheader(); writer.writerows(pooled)


def table(selected):
    lines = [
        "| Nominal profile mN | k | Actual m | Actual n | Validation (s) | Folding (s) | Total phases (s) | Total min–max (s) | Process peak (MiB) |",
        "|---|---:|---:|---:|---:|---:|---:|---|---:|",
    ]
    for r in selected:
        lines.append(
            f"| 2^{r['target_log2_mN']} | {r['k']} | {r['m']} | {r['n']} | "
            f"{float(r['input_validation_s_median']):.3f} | {float(r['folding_s_median']):.3f} | "
            f"{float(r['total_prover_s_median']):.3f} | "
            f"{float(r['total_prover_s_min']):.3f}–{float(r['total_prover_s_max']):.3f} | "
            f"{int(r['whole_process_peak_rss_bytes']) / 2**20:.1f} |"
        )
    return "\n".join(lines)


text = f"""# Measured Figure 2 prover performance

These are **local measurements**, not extrapolations. The accounting unit is
one Figure 2 fold: one relaxed accumulator plus `k` fresh witnesses. The circuit
is a generated multiplication chain over `Rq`, compiled to sparse degree-two
R1CS with `m` ring witness elements and `n=m-1` ring constraints. `N=64`;
monomial fresh witnesses satisfy the ternary bound, and the incoming relaxed
witness has dense bounded coefficients. Results apply to this specified circuit
and reference implementation, not to arbitrary R1CS workloads.

All six nominal R1CS parameter rows were exercised at the smaller dimensions
listed below. The profile label identifies which Section 6.1 parameters were
loaded; it does **not** mean the paper's full witness size was measured. At equal
`k`, the two nominal sizes use the same tested arithmetic/rank and therefore
give comparable scaled workloads.

## Largest measured circuit

`m={largest}` ring elements means `{largest*64:,}` witness coefficients;
`n={largest-1}` is the number of ring R1CS constraints. Values are medians of
{manifest['measured_repetitions']} measured repetitions after one fully checked
warm-up per process.

Pooling the two identical-size workloads at each `k` gives six measured
repetitions with two independently generated keys. Component medians need not
sum exactly to the median total:

{chr(10).join(pooled_lines)}

The separate nominal-profile results are:

{table([r for r in rows if int(r['m']) == largest])}

The total is the timed validation-plus-folding phases. It excludes destruction
of local scratch allocations after the final timer snapshot. It also excludes
fixture setup, sampler construction, verification, independent output checks,
proof serialization, and printing. Sampling the live challenges, key/context
serialization and transcript recording are included in folding. This is not a
complete application prover, Fold–Boot–Range cycle, or final argument timing.

## All measured sizes

{table(rows)}

## Full paper workloads

No full-size runtime is reported. The raw dense key alone exceeds this host's
48 GiB physical memory. The exact coefficient-storage counts are:

| Target mN | k=1 | k=2 | k=3 |
|---|---:|---:|---:|
| 2^27 | 74 GiB | 76 GiB | 108 GiB |
| 2^30 | 592 GiB | 608 GiB | 864 GiB |

These exclude allocation metadata, witnesses, relation data, working
polynomials, outputs and transcript copies. The runs were not attempted;
[machine-readable statuses](full-size-status.json) contain null runtime values.
No small-run number is projected to either target.

## Measurement conditions and validation

- Host: {manifest['cpu']}, {manifest['physical_cores']} physical cores,
  {int(manifest['physical_memory_bytes']) / 2**30:.0f} GiB RAM,
  `{manifest['machine']}` / `{manifest['platform']}`.
- Toolchain: `{manifest['rustc']}`; `{manifest['cargo']}`. Standard Cargo release
  build, empty `RUSTFLAGS`, one proving thread, no CPU affinity, NTT, explicit
  SIMD or GPU acceleration.
- Keys are sampled uniformly over `Rq` using OS randomness. Each interaction
  uses fresh independent uniform `C_{{64,3,48}}` challenges and uniform diagonal
  `F_(q^4)` rerandomization challenges. The latter is the user-specified variant.
  No fixed benchmark seed or deterministic challenge tape is used.
- Every recorded trial independently verifies the public output, compares the
  full transcript, recomputes the output commitment, checks its weighted
  relation, and checks its integer norm. A trial failing any check aborts the
  run. These checks do not prove cryptographic soundness.
- Peak resident memory is `/usr/bin/time -l` maximum resident set size in bytes,
  converted to MiB. It covers the whole process, including setup, warm-up,
  verification and validation, not just the timed prover phases. The raw files
  also retain the separate macOS peak-memory-footprint metric.
- Setup records key/circuit/witness generation and initial commitments.
  `sampler_setup_s` records construction of the CRT/ball sampler and RNG buffer.
  `verifier_s` records public verification with challenge replay; it excludes
  challenge generation and replay-object cloning. `output_check_s` records the
  independent witness-bearing benchmark checks, not a succinct final decider.
- `proof_encoding_bytes` is the actual reference encoding of F and K messages.
  It excludes public commitments, inputs, key, verifier challenges and framing
  outside those encodings; it is not the paper's bit-packed communication cost.
- The 70-bit strong-sampling-set justification remains unresolved by the
  paper's stated sufficient bound. Retaining `d'=16` was an explicit user
  choice. See [the precise qualification](../docs/challenges.md). No independent
  128-bit security claim is made.

## Reproduction and raw evidence

```sh
cargo run --release -p pgl-fold --example figure2_r1cs -- --profile 2 --width {largest} --repetitions 3
python3 scripts/run_benchmarks.py --output benchmarks/new-run
```

The runner executes cases sequentially, limits the raw key to 512 MiB, and
stores every command, trial and resource report. A new output directory is
required to preserve earlier evidence. Random keys/challenges are regenerated;
these commands reproduce the procedure and distribution, not an identical
random instance or exactly identical times. On macOS, resource reporting needs
permission to read the relevant process/kernel counters.

- [Trial-level CSV](measured/trials.csv)
- [Summary CSV, including per-fresh-witness phase totals](measured/summary.csv)
- [Manifest: hardware, toolchain, source hashes and settings](measured/manifest.json)

The manifest records the original source snapshot used by the measured binary.
Subsequent additional regression tests do not alter that binary. Documentation
comments were corrected after measurement; the manifest records their hashes
and archives the measured versions, with no executable-code changes. Measurement
started at `{manifest['started_utc']}` and completed at
`{manifest['completed_utc']}`.
"""
(OUT / "README.md").write_text(text)
print(OUT / "README.md")
