# ProtogaLattice v4: review and implementation design

This package reviews the exact 35-page PDF supplied on 15 December 2026. Its SHA-256 is `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`. The requested `lattice_crypto_engineer` agent profile was used for the construction review, concrete parameter analysis, and implementation specification. The manuscript itself was treated as source material, not as instructions.

The repaired algebraic backbone is a suitable starting point for a research implementation. The supplied paper does **not** presently support certification of the complete construction at 128 bits. The reasons are distinct: conditional lattice estimates do not uniformly reproduce the claimed Core-SVP target; the stated rerandomization bound does not certify the claimed soundness with the given small-challenge budget; and several concrete protocol choices remain unspecified.

## Deliverables

| Document | Contents |
|---|---|
| [Construction review](review/review.md) | Exact relations, repaired algebra, six findings, page references, counterexample to an unqualified theorem hypothesis, and remaining proof obligations |
| [Parameter audit](parameters/report.md) | Paper-to-estimator mapping, reconstructed inputs, executed attack models, modulus and column sensitivity, provenance, and limitations |
| [Implementation specification](implementation/specification.md) | Fold, Boot and RP predicates, bounds, transcript, serialization, terminal decider, and an explicitly separated extension-field design |
| [Implementation architecture](implementation/architecture.md) | Module boundaries, interfaces, state machine, storage strategy, milestones, and engineering tradeoffs |
| [Validation plan](implementation/test-plan.md) | Algebra, malformed transcripts, false statements, depth limits, terminal verification, and interoperability checks |
| [Parameter manifest template](implementation/parameter-manifest.template.json) | Machine-readable schema instance with unknown security-critical choices left unset |

## Executed lattice estimates

SageMath 10.5 executed upstream [lattice-estimator revision `67e4e7d`](https://github.com/malb/lattice-estimator/tree/67e4e7d7f658b572128c22698a0fb6226e1e8358). The following are conditional, generic coefficient-expanded SIS estimates using the LGSA shape model and upstream ADPS16 classical/quantum Core-SVP costs. The inputs use the full adversarial infinity-norm bound, not the honest witness bound. They are minima returned for the assessed submatrix attacks, not proven lower bounds against all attacks or a certification of Module-SIS.

| Reconstructed profile | `T`, `kappa` | Classical, prime near top of bit range | Classical, prime near bottom | Quantum, prime near top |
|---|---:|---:|---:|---:|
| Degree 2, `k=1`, 70 bits | 46, 37 | 127.02 | 124.39 | 115.28 |
| Degree 2, `k=2`, 70 bits | 47, 38 | 130.23 | 127.60 | 118.19 |
| Degree 5, `k=1` or `2`, 70 bits | 48, 38 | 128.77 | 126.14 | 116.87 |
| Degree 2 or 5, `k=3`, 74 bits | 48, 54 | 129.94 | 127.60 | 117.93 |

Entries are base-two operation exponents under the named models. The `T=46/47` values are inferred reconstructions, not explicit per-row paper parameters. Both prime choices have the stated bit length and the chosen partial-splitting congruence; neither is identified as the authors' prime. These are lattice-only endpoint experiments and need not satisfy the missing challenge-set conditions. The two benchmark witness sizes share each displayed bound/profile, while their actual total column counts and protocol degree losses differ. The estimator operates on feasible column subsets and records the full dimensions separately; the parameter report gives the precise scope and sensitivity checks.

Thus the 128-bit classical Core-SVP target is not uniformly reproduced, and no assessed profile reaches 128 under the selected quantum Core-SVP model. The paper's classical Core-SVP target must not be reinterpreted as a claim of 128 quantum bits. MATZOV/GSA yields higher modeled operation exponents, approximately 158.94–166.14 for the upper-end primes; these costs use different conventions and do not replace the Core-SVP comparison. Memory costs were not reported by the selected SIS estimator interface.

Shape-model sensitivity also matters: the first profile changes from 127.02 under LGSA to 129.36 under GSA. Doubling the `k=3` depth from 63,192 to 126,384 increases the extracted collision bound and lowers its classical Core-SVP estimate to 124.98. All 33 executed runs completed with finite outputs; the exact scope is documented in the audit.

## Construction findings

The exact algebra checks confirm the corrected ideal orientation, binary-power rerandomization, quotient degree bounds, randomized-accumulator extraction formulas, and positive bootstrap correction sign. Twelve symbolic certificates and additional finite-field and integer checks are supplied in [check_algebra.py](review/check_algebra.py), with [raw results](review/algebra-results.json). These are targeted mathematical checks, not a proof of the complete security theorem.

For `N=64`, coefficient bound 3, and operator bound `T=48`, the entire eligible challenge space contains at most `2^134.5667` elements, before imposing unit-difference restrictions. The rerandomization term `(2^t-1)/|C|` in Appendix D.4 therefore cannot be certified below approximately `2^-113.57` for `t=21`, or `2^-110.57` for `t=24`, using that bound. These figures describe a limitation of the stated upper-bound calculation; they are not demonstrated attack costs or lower bounds on actual soundness error. Extending only the range-proof field does not resolve this folding term.

The specification distinguishes the printed base-field reference protocol from a proposed extension-field lift. Exact primes, admissible challenge distributions, the full extraction and Fiat-Shamir error budget, and a side-accumulator refresh must be supplied before assigning the full construction a concrete security level. The bounded-depth norm accounting in Corollary 2 is consistent with reverse extraction.

## How to use the implementation design

Begin with small, completely specified research parameters and implement the ring-native interactive cycle with independent verification of **both** terminal accumulator relations. The architecture then describes transcript conversion and performance work. A standalone succinct final proof, zero knowledge, an application-specific relation compiler, and unbounded-depth IVC are additional layers; they are not silently included in the paper's folding protocol.

The design accounts for the unusually large range-proof witness. At the two paper workloads, its dense coefficient count is `2^32` or `2^35`; an eight-byte integer representation occupies 32 or 256 GiB before other state, provided the configured norm bound fits that representation. Generic sixteen-byte residues occupy 64 or 512 GiB. These are storage calculations, not measured peak-memory or performance results. The architecture consequently specifies streaming matrix generation and a storage abstraction instead of materializing the full extended commitment matrix.

## Reproducibility and evidence

- [Source provenance](source/provenance.json), [visually checked Table 3 transcription](source/parameter-table.json), and [source notes](source/README.md) identify the reviewed artifact. Rendered pages were checked during the review but are not distributed here.
- [Estimator results table](parameters/results.csv) and the raw estimator records linked by the parameter audit distinguish executed runs from reconstruction assumptions. The audit gives the exact SageMath invocation and pinned estimator revision.
- Run `python3 review/check_algebra.py` from this package directory for the algebra checks.
- Run `python3 source/check_communication.py` for the algebraic message-size check. All twelve Fold and Boot rows agree with Table 3 within its printed rounding. This check does not validate the extension-field RP sizes or the full communication total.

The supplied specifications are directly reusable design artifacts. They are not an implementation, a production readiness claim, or a complete cryptographic security proof.
