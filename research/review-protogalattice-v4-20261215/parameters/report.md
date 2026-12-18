# ProtogaLattice v4: concrete lattice parameter review

**Conclusion.** The supplied PDF does not specify enough information to reproduce an exact 128-bit parameter set. Conditional estimates were nevertheless **executed**, using its stated dimensions and Corollary 2 norm bound, an explicit reconstruction of missing per-row values, and representative primes. Under the upstream classical Core-SVP/LGSA model, the reconstructed degree-2, k=1 row gives **127.02 bits**, even with a prime near the upper end of the stated 70-bit interval. Other upper-end reconstructions give 128.77–130.23 classical Core-SVP bits. The corresponding quantum Core-SVP model gives only 115.28–118.19 bits. These are heuristic lattice attack costs, not a proof of protocol security or an executed cryptanalytic break.

The manuscript says “128 bits of Core-SVP security” (PDF p.20) without an exact estimator invocation or an explicit classical/quantum convention. It should not be read as establishing 128-bit quantum security. Larger MATZOV operation estimates use a different model and do not resolve a discrepancy with a specifically claimed Core-SVP threshold.

## Provenance and evidence

- Source: `ProtogaLattice_v4 (1).pdf`, 35 pages; SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`.
- Estimator: [malb/lattice-estimator](https://github.com/malb/lattice-estimator), unmodified commit [`67e4e7d7f658b572128c22698a0fb6226e1e8358`](https://github.com/malb/lattice-estimator/tree/67e4e7d7f658b572128c22698a0fb6226e1e8358), dated 2026-11-27.
- Runtime: installed SageMath 10.5, Python 3.12.5, macOS arm64. No replacement estimator or approximate Python port was used.
- `run_estimates.sage.py` contains the exact API calls; `raw-*.jsonl` preserve input records, complete returned cost representations and fields, runtime, provenance, and errors; `results.csv` is the derived comparison table. `derive_parameters.py` checks the integer reconstruction independently of Sage.
- Model source: [SIS dispatcher](https://github.com/malb/lattice-estimator/blob/67e4e7d7f658b572128c22698a0fb6226e1e8358/estimator/sis.py), [SIS attack implementation](https://github.com/malb/lattice-estimator/blob/67e4e7d7f658b572128c22698a0fb6226e1e8358/estimator/sis_lattice.py), [reduction models](https://github.com/malb/lattice-estimator/blob/67e4e7d7f658b572128c22698a0fb6226e1e8358/estimator/reduction.py), and [shape simulators](https://github.com/malb/lattice-estimator/blob/67e4e7d7f658b572128c22698a0fb6226e1e8358/estimator/simulator.py).

## Exact problem being estimated

The paper's assumption is coefficient-infinity-norm Module-SIS over

$$
 R=\mathbb Z[X]/(X^{64}+1),\qquad R_q=R/qR,
$$

with a uniformly sampled module matrix $\widehat A\in R_q^{\kappa\times\widehat m}$, and target a nonzero $x\in R^{\widehat m}$ such that $\widehat A x=0\pmod q$ and $\|x\|_\infty\le B_{\rm sis}$. Here $\widehat m=2^h m$, with $h=5$, includes the complete extension commitment used by the range proof. The Ajtai commitment in §2.6 is deterministic, so the manuscript adds **no independent commitment-randomness coordinates**. This absence is not a hiding argument.

The generic coefficient-expanded model has

$$
 n_{\rm scalar}=64\kappa,\qquad
 m_{\rm scalar}=64\widehat m=
 \begin{cases}2^{32}&mN=2^{27},\\2^{35}&mN=2^{30}.\end{cases}
$$

The two benchmark sizes therefore share the finite-submatrix attacks evaluated below. They do not have identical complete attack surfaces: additional columns and module structure remain relevant. Coefficient expansion preserves structure and does not turn the matrix into an independently uniform scalar matrix; the estimates use the usual generic-lattice heuristic. No claim about structure-specific attacks follows.

The API uses `SIS.Parameters(..., norm=oo, m=m_attack)`. There is **no** conversion of the infinity bound into an unrelated Euclidean bound, and no use of the constructor's automatically chosen column count. Neither an LWE secret distribution nor an LWE error distribution occurs in the assumption being tested, so LWE primal/dual/BKW estimates would answer a different question.

### Large-column handling

Passing the actual $2^{32}$ or $2^{35}$ columns into this revision's infinity-norm estimator would cause enormous basis-shape arrays. The computations instead explicitly select a scalar submatrix with $m_{\rm attack}=4n_{\rm scalar}$; a solution is extended by zeros to all omitted columns. This is a legitimate candidate attack on the full instance, subject to the same generic shape assumptions. The result is a heuristic attack-cost upper estimate over the assessed choices, **not a security lower bound or exhaustive optimization over the actual columns**. The full dimensions are retained in every raw record.

For the explicit k=3 profile, 2n, 4n, and 8n column runs all returned the same classical and quantum Core-SVP costs. LGSA can contain trailing unit-length Gram–Schmidt coordinates, so equal costs with different reported dimensions are not an error. MATZOV/GSA selected smaller nonzero subdimensions through its `zeta` optimization.

## Reconstructing the adversarial norm

The collision bound is the one in **Corollary 2, PDF p.29**, including extraction and range-proof composition. It is not the honest fresh bound B=1 or the accumulator bound alone. Set $k'=2$, $\rho=(2T)^k$, and $\rho'=(2T)^2$. For a stable cycle with the smallest integer base compatible with the paper's inequalities,

$$
 b=3T^2,\quad \gamma=3T(b-1),\quad
 \gamma'=T\gamma+(2k-1)T+1,
$$

$$
 \gamma_{\rm ext}=(2k+1)(2T)^k\gamma',\qquad
 \gamma'_{\rm ext}=4\gamma(2T)\frac{b^2-1}{b-1}
 =4\gamma(2T)(b+1).
$$

These satisfy $b=\lceil\sqrt{\gamma'+1}\rceil$. Let

$$
 \Delta=T(\gamma+\gamma'+k+1),\quad B_D=D\Delta,
$$

$$
 M=\max\{2\rho\gamma_{\rm ext},2\rho'\gamma'_{\rm ext}\},
$$

$$
 B_{\rm sis}(D)=\max\{M,
 4\rho B_D+2T\gamma_{\rm ext},
 4\rho' B_D+2T\gamma'_{\rm ext}\}.
$$

The maximum zero-overhead depth is

$$
 D_0=\min\left\{
 \left\lfloor\frac{M-2T\gamma_{\rm ext}}{4\rho\Delta}\right\rfloor,
 \left\lfloor\frac{M-2T\gamma'_{\rm ext}}{4\rho'\Delta}\right\rfloor
 \right\}.
$$

The reconstructed rows are:

| Relation degree | k | T | κ | b | γ | γ′ | log₂ B_sis at D≤D₀ | D₀ |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 | 1 | 46 | 37 | 6348 | 875886 | 40290803 | 54.94338 | 537 |
| 2 | 2 | 47 | 38 | 6627 | 934266 | 43910644 | 55.19160 | 549 |
| 5 | 1 | 48 | 38 | 6912 | 995184 | 47768881 | 55.43459 | 561 |
| 5 | 2 | 48 | 38 | 6912 | 995184 | 47768977 | 55.43459 | 561 |
| 2 or 5 | 3 | 48 | 54 | 6912 | 995184 | 47769073 | 68.82670 | 63192 |

**Evidence boundary:** Table 2 explicitly gives T=48 and b=6912 only for its degree-2, 2²⁷, k=3 example. T=46 and T=47 are inferred choices that exactly reproduce Table 3's D₀=537 and 549; they are not explicitly supplied per-row parameters. T=48 reproduces the remaining depths. This consistency is useful evidence but does not establish that these were the author's actual estimator inputs. `parameter-records.json` marks every reconstruction and leaves exact `q` and `C` unset.

For the explicit Table 2 example, the derived bound is exactly

$$
 B_{\rm sis}=523482595962296205312.
$$

## Modulus selection for the experiment

The PDF specifies 70-bit or 74-bit primes, not their values. We use the nearest primes at each end of those bit-length intervals that satisfy $q\equiv33\pmod{64}$. This matches the explicit Table 2 splitting choice $d_1=16$ for N=64. The same congruence is only an experimental convention for the other rows: their exact splitting choices are not supplied.

The concrete primes appear in the raw files and the table below. None is presented as an approved replacement parameter set. In particular, membership in this congruence class does not by itself prove that an unspecified challenge set C has unit differences, the stated cardinality, or operator bound T. Low-end 74-bit choices may fail the sufficient small-norm inequality used to justify a coefficient-bound-3 challenge construction. They are still useful **lattice-only sensitivity inputs**, and must not be interpreted as valid complete protocol instantiations.

| Bit length | Endpoint | Representative prime q |
|---:|---|---:|
| 70 | high | 1180591620717411302689 |
| 70 | low | 590295810358705655521 |
| 74 | high | 18889465931478580853729 |
| 74 | low | 9444732965739290428129 |

For all runs, B_sis < (q−1)/2; no result arose from the estimator's trivial-SIS regime. This check is necessary, not a security guarantee.

## Executed attack estimates

`core-classical` uses upstream ADPS16 classical cost and LGSA: the reduction exponent is 0.292β. `core-quantum` uses upstream `ADPS16(mode="quantum")` and LGSA: the reduction exponent is 0.265β. This is an independently selected quantum cost model, not halving a classical exponent. `matzov` uses upstream MATZOV and GSA, including the estimator's reduction and sieve costs. The two Core-SVP models omit substantial polynomial factors, so their numbers are not directly comparable to MATZOV's estimated operation counts.

All rows below use representative primes near the **upper** interval endpoint, and the reconstructed norms above. The figure reported is log₂ of the returned `rop`. The quantum runs selected the same β as the classical Core-SVP runs. All main runs returned per-attempt `prob=1` and `repetitions=1` under the estimator's sampling model; target amplification probability defaults to 0.99. These are model outputs, not experimentally measured attack success rates.

| Profile | Classical Core-SVP | Quantum Core-SVP | Core β / lattice d | MATZOV/GSA log₂ operations | MATZOV β / lattice d |
|---|---:|---:|---:|---:|---:|
| d2-k1 | 127.020 | 115.275 | 435 / 9471 | 163.096 | 462 / 4725 |
| d2-k2 | 130.232 | 118.190 | 446 / 9727 | 166.139 | 472 / 4860 |
| d5-k1 | 128.772 | 116.865 | 441 / 9727 | 164.412 | 466 / 4853 |
| d5-k2 | 128.772 | 116.865 | 441 / 9727 | 164.412 | 466 / 4853 |
| k3 | 129.940 | 117.925 | 445 / 13824 | 158.941 | 445 / 6746 |


The estimator did not return a `mem` field for these successful SIS runs. Thus **attack memory is unreported**, not zero. The sieving models require substantial memory; the results do not establish polynomial-space attack costs.

### Sensitivity

Near the **lower** bit-length endpoint, classical Core-SVP estimates are:

| Profile | Classical Core-SVP | Quantum Core-SVP | β |
|---|---:|---:|---:|
| d2-k1 | 124.392 | 112.890 | 426 |
| d2-k2 | 127.604 | 115.805 | 437 |
| d5-k1 | 126.144 | 114.480 | 432 |
| d5-k2 | 126.144 | 114.480 | 432 |
| k3 | 127.604 | 115.805 | 437 |


Thus the modulus bit length alone cannot establish the target. For every reconstructed profile, this endpoint experiment falls below 128 classical Core-SVP bits.

For the Table 2 k=3 profile, the 2n/4n/8n column sensitivity gives the same 129.940 classical and 117.925 quantum exponents at the high prime. Additional depth and shape results are recorded below.

| Variation | Model | log₂ cost | β | Selected d |
|---|---|---:|---:|---:|
| k3, D=126384 | core-classical | 124.976 | 428 | 13824 |
| k3, D=126384 | core-quantum | 113.420 | 428 | 13824 |
| d2-k1, GSA instead of LGSA | core-classical-gsa | 129.356 | 443 | 5993 |
| k3, GSA instead of LGSA | core-classical-gsa | 129.940 | 445 | 7212 |

At twice the advertised k=3 zero-overhead depth, the exact new bound is 1046936769260084527104, and the classical Core-SVP estimate falls to 124.976 bits. The degree-2, k=1 shape sensitivity changes the estimate from 127.020 (LGSA) to 129.356 (GSA), demonstrating why the missing simulator choice matters.

Increasing D beyond D₀ requires a larger collision bound or a proved refresh operation for the side accumulator. A claim of unchanged lattice security after arbitrary additional cycles is not justified by the fixed B_sis calculation.

### Attack coverage

For infinity-norm SIS, this pinned upstream dispatcher runs its lattice attack. Its additional `large_norm` attack is activated only for Euclidean-norm inputs with Euclidean target above q. That interface was inspected; it was not invoked on a fabricated Euclidean version of the paper's infinity problem. There was no silent dropping of exceptions or infinite results. These computations do not cover every combinatorial or algebraic algorithm, module-specific attacks, alternative quantum resource models, or arbitrary increases of the number of columns.

## Required changes before a security claim or implementation profile

1. Publish exact q, C and its sampler, splitting data, and each row's T, b, γ, γ′, κ, m, h and supported depth. Supply a machine-readable parameter manifest and the estimator invocation/commit.
2. State whether the target is classical Core-SVP, quantum Core-SVP, a named operation-count model, or a separately budgeted protocol target. Retune parameters against the chosen model and the complete extracted collision bound; the first reconstructed row does not reproduce the stated classical Core-SVP threshold.
3. Reassess B_sis after any repair to extraction, range proofs, the challenge distribution, or side-accumulator refresh. Those choices can change both the norm bound and the matrix dimensions.
4. Budget interactive knowledge error, Fiat–Shamir losses, challenge sampling bias, hash security and total cycle count separately. A per-cycle error of 2⁻¹²⁸ does not automatically give that error for an entire multi-cycle computation. The construction review identifies additional proof obligations and a challenge-cardinality problem independent of these lattice estimates.
5. Keep the implementation manifest experimental until the exact profile and the protocol proof are complete. A passing generic lattice-estimator run is not a soundness, zero-knowledge, QROM, or unbounded-depth composition theorem.

## Reproduction

Fetch the unmodified pinned estimator using `python3 scripts/fetch_estimator.py` from the repository root. On a host with SageMath, then run the following from this directory (set `SAGE` to its executable as needed):

```sh
export SAGE=/path/to/sage
export DOT_SAGE=/tmp/protogalattice-estimator-sage
mkdir -p "$DOT_SAGE"
python3 derive_parameters.py
"$SAGE" -python run_estimates.sage.py
"$SAGE" -python run_estimates.sage.py --edge low --models core-classical,core-quantum --out raw-low-q.jsonl
"$SAGE" -python run_estimates.sage.py --profile k3 --models core-classical,core-quantum --factor 8 --out raw-columns8.jsonl
./run_sensitivity.sh
python3 summarize.py
```

Raw files append each completed invocation rather than overwriting evidence; use a fresh output directory for a fresh independent run. The scripts assert the estimator commit. All bounds and dimensions are explicit, and `catch_exceptions=False` prevents the upstream batch wrapper from silently concealing a failed attack. The driver records any resulting exception with the full input record. This review measures the estimator's computations, not a running ProtogaLattice prover/verifier or actual lattice reduction.
