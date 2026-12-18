# Measured Figure 2 prover performance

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

`m=1024` ring elements means `65,536` witness coefficients;
`n=1023` is the number of ring R1CS constraints. Values are medians of
3 measured repetitions after one fully checked
warm-up per process.

Pooling the two identical-size workloads at each `k` gives six measured
repetitions with two independently generated keys. Component medians need not
sum exactly to the median total:

| k | Runs | Validation (s) | Folding (s) | Total phases (s) |
|---:|---:|---:|---:|---:|
| 1 | 6 | 3.520 | 3.395 | 6.915 |
| 2 | 6 | 4.369 | 3.688 | 8.056 |
| 3 | 6 | 7.719 | 4.248 | 11.982 |

The separate nominal-profile results are:

| Nominal profile mN | k | Actual m | Actual n | Validation (s) | Folding (s) | Total phases (s) | Total min–max (s) | Process peak (MiB) |
|---|---:|---:|---:|---:|---:|---:|---|---:|
| 2^27 | 1 | 1024 | 1023 | 3.521 | 3.395 | 6.917 | 6.913–6.923 | 318.8 |
| 2^27 | 2 | 1024 | 1023 | 4.367 | 3.691 | 8.056 | 8.053–8.080 | 332.3 |
| 2^27 | 3 | 1024 | 1023 | 7.748 | 4.255 | 12.005 | 12.002–12.022 | 310.1 |
| 2^30 | 1 | 1024 | 1023 | 3.514 | 3.389 | 6.903 | 6.898–6.925 | 319.9 |
| 2^30 | 2 | 1024 | 1023 | 4.370 | 3.686 | 8.056 | 8.053–8.062 | 294.8 |
| 2^30 | 3 | 1024 | 1023 | 7.717 | 4.241 | 11.956 | 11.956–11.962 | 416.0 |

The total is the timed validation-plus-folding phases. It excludes destruction
of local scratch allocations after the final timer snapshot. It also excludes
fixture setup, sampler construction, verification, independent output checks,
proof serialization, and printing. Sampling the live challenges, key/context
serialization and transcript recording are included in folding. This is not a
complete application prover, Fold–Boot–Range cycle, or final argument timing.

## All measured sizes

| Nominal profile mN | k | Actual m | Actual n | Validation (s) | Folding (s) | Total phases (s) | Total min–max (s) | Process peak (MiB) |
|---|---:|---:|---:|---:|---:|---:|---|---:|
| 2^27 | 1 | 16 | 15 | 0.055 | 0.021 | 0.077 | 0.074–0.077 | 7.2 |
| 2^27 | 2 | 16 | 15 | 0.066 | 0.029 | 0.096 | 0.095–0.096 | 8.2 |
| 2^27 | 3 | 16 | 15 | 0.118 | 0.041 | 0.158 | 0.158–0.159 | 10.2 |
| 2^30 | 1 | 16 | 15 | 0.054 | 0.021 | 0.076 | 0.075–0.076 | 7.1 |
| 2^30 | 2 | 16 | 15 | 0.065 | 0.029 | 0.094 | 0.094–0.096 | 8.3 |
| 2^30 | 3 | 16 | 15 | 0.117 | 0.041 | 0.157 | 0.157–0.158 | 7.8 |
| 2^27 | 1 | 64 | 63 | 0.217 | 0.114 | 0.331 | 0.327–0.338 | 23.1 |
| 2^27 | 2 | 64 | 63 | 0.267 | 0.136 | 0.403 | 0.397–0.404 | 24.4 |
| 2^27 | 3 | 64 | 63 | 0.478 | 0.165 | 0.644 | 0.636–0.647 | 32.8 |
| 2^30 | 1 | 64 | 63 | 0.216 | 0.113 | 0.329 | 0.326–0.333 | 23.1 |
| 2^30 | 2 | 64 | 63 | 0.268 | 0.135 | 0.402 | 0.402–0.405 | 24.2 |
| 2^30 | 3 | 64 | 63 | 0.474 | 0.165 | 0.639 | 0.639–0.640 | 32.8 |
| 2^27 | 1 | 256 | 255 | 0.874 | 0.625 | 1.499 | 1.496–1.503 | 101.9 |
| 2^27 | 2 | 256 | 255 | 1.101 | 0.702 | 1.802 | 1.777–1.812 | 107.0 |
| 2^27 | 3 | 256 | 255 | 1.929 | 0.820 | 2.749 | 2.745–2.759 | 150.0 |
| 2^30 | 1 | 256 | 255 | 0.877 | 0.622 | 1.504 | 1.495–1.508 | 102.3 |
| 2^30 | 2 | 256 | 255 | 1.082 | 0.700 | 1.790 | 1.778–1.801 | 106.8 |
| 2^30 | 3 | 256 | 255 | 1.929 | 0.817 | 2.745 | 2.740–2.756 | 149.7 |
| 2^27 | 1 | 1024 | 1023 | 3.521 | 3.395 | 6.917 | 6.913–6.923 | 318.8 |
| 2^27 | 2 | 1024 | 1023 | 4.367 | 3.691 | 8.056 | 8.053–8.080 | 332.3 |
| 2^27 | 3 | 1024 | 1023 | 7.748 | 4.255 | 12.005 | 12.002–12.022 | 310.1 |
| 2^30 | 1 | 1024 | 1023 | 3.514 | 3.389 | 6.903 | 6.898–6.925 | 319.9 |
| 2^30 | 2 | 1024 | 1023 | 4.370 | 3.686 | 8.056 | 8.053–8.062 | 294.8 |
| 2^30 | 3 | 1024 | 1023 | 7.717 | 4.241 | 11.956 | 11.956–11.962 | 416.0 |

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

- Host: Apple M4 Pro, 14 physical cores,
  48 GiB RAM,
  `arm64` / `macOS-26.6.2-arm64-arm-64bit-Mach-O`.
- Toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`; `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`. Standard Cargo release
  build, empty `RUSTFLAGS`, one proving thread, no CPU affinity, NTT, explicit
  SIMD or GPU acceleration.
- Keys are sampled uniformly over `Rq` using OS randomness. Each interaction
  uses fresh independent uniform `C_{64,3,48}` challenges and uniform diagonal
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
cargo run --release -p pgl-fold --example figure2_r1cs -- --profile 2 --width 1024 --repetitions 3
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
started at `2026-12-18T13:27:10.877351+00:00` and completed at
`2026-12-18T13:34:46.988800+00:00`.
