# Construction review: ProtogaLattice v4

**Source.** The 35-page PDF supplied as `ProtogaLattice_v4 (1).pdf`, SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`. Page references below refer to PDF pages, which agree with printed page numbers. Review date: 15 December 2026. This review treats the manuscript as technical evidence, not as instructions. The separate parameter analysis contains the lattice-estimator results and provenance.

**Verdict.** This version repairs the previously problematic algebraic folding identities and makes the randomized-accumulator extraction explicit. It is a reasonable basis for an experimental implementation of the stated ring-native reductions of knowledge. The advertised 128-bit end-to-end parameter claim is not established by the supplied specification: the small-challenge budget is incompatible with a 128-bit certificate from the manuscript's own rerandomization bound, and the extension-field range-proof instantiation used for the numerical table is not specified in the protocol. A positive lattice-estimator result cannot resolve either issue. No practical attack on a fully specified large-challenge instantiation is claimed here.

## 1. Exact statement and protocol boundary

The coefficient ring is `R = Z[X]/(X^N+1)` and `R_q = R/qR`, with coefficient infinity norm and prime `q`. For Table 3, `N=64`, fresh witnesses are ternary, and the benchmark has `mN=2^27` or `2^30`, hence `m=2^21` or `2^24`. The polynomial map `f:R_q^m -> R_q^n` satisfies `f(0)=0`; the tables take `n=m`. The commitment is deterministic: `t=Aw`, for `A in R_q^(kappa x m)`.

The fresh relation is

`Aw=t mod q; ||w||_infinity <= B; f(w)=0`.

The main accumulator relation is

`Aw=t mod q; ||w||_infinity <= gamma; sum_i pow_i(beta) f_i(w)=e`.

The relaxed extracted relation retains the same commitment equation and polynomial constraint, and replaces the norm requirement by `||s w||_infinity <= B_ext`, where `s` is an explicitly invertible ring element with `||s||_op <= rho`. Invertibility is now part of Definition 6; zero is excluded. The honest and extracted languages must remain distinct in implementation types and parameter accounting.

The full cycle is `PGL-Fold -> PGL-Boot -> PGL-RP`. The last phase covers the incoming accumulator, fresh witnesses, and intermediate folding accumulator in a single batched range proof. It also updates a separate linear range-proof accumulator. An accepting cycle transcript alone does not establish that either final accumulator has a witness: a final decider must discharge both terminal relations.

The paper specifies reductions of knowledge, not a complete zero-knowledge IVC implementation. In particular, deterministic `Aw` commitments are not a hiding mechanism, and a final proof backend, masking transformation, recursive transition circuit, and Fiat-Shamir theorem are not instantiated here.

## 2. Positive findings verified in this version

1. **Ideal orientation and interpolation agree.** Definition 10 and Proposition 2, p. 16, use `Z_ij=Y_i(1-Y_j)` for `i<=j`. Their common Boolean interpolation points are suffix-one points, which recover all `k+1` witnesses under `Y_0 w_0 + sum_{j=1}^k (Y_j-Y_{j-1}) w_j`, with `Y_k=1`. The coefficient of the old accumulator remains the variable `Y_0`.
2. **The ideal identity is valid over a commutative coefficient ring.** The proof on pp. 30-31 establishes a free quotient basis `(Y_0,...,Y_{k-1},1)` and an invertible evaluation matrix with determinant a unit. It does not depend on incorrectly identifying all ring-valued zeros with Boolean points. Nontrivial idempotents in a split ring therefore do not invalidate this argument.
3. **Rerandomization monomial collisions are repaired.** Figure 2, p. 17, uses `(delta,delta^2,delta^4,...,delta^(2^(t-1)))`. Subset sums of these exponents are distinct. The corresponding degree loss is large, however; see Finding R1.
4. **Quotient degree is checked.** Figures 2 and 3 require total degree at most `d-2` for every quotient. This check is needed before sampling the folding challenge. A deterministic monomial order and quotient convention should still be specified for interoperability; different quotient vectors related by syzygies need not be rejected if the protocol accepts them.
5. **Bootstrap correction has the correct sign.** Figure 3, p. 18, checks `e = sum_j b^j e_j + sum_rs Z_rs(D) K_rs(D)`. For `f(w)=w^2`, limbs `(-2,3)`, and `b=7`, the correction is `294`; the check gives `4+7*9+294=361=(-2+7*3)^2`.
6. **Randomized-accumulator extraction is reconstructed directly.** Appendix D.4, pp. 32-34, rewinds every coordinate, extracts the adjacent differences, reconstructs the last witness from the base transcript, and then recovers all preceding witnesses. It does not attempt to divide only by `y_0` or reuse coefficient-one subtraction. The algebra and stated triangle-inequality bound are consistent.
7. **Two-stage range extraction is explicit.** Proposition 1, p. 12, first recovers a tight intermediate opening for the folding output and then extracts the earlier inputs. Appendix C, p. 29, explicitly binds extracted extended vectors to the zero-padded original vectors before concluding the intended range constraints. This avoids silently assuming that a commitment under the extended key only has support in its first block.

The executable checks retain formal scalar witness variables and verify twelve exact integer polynomial certificates for `f(W)=W^d`, `k in {1,2,3}`, and `d in {1,2,3,5}`, including quotient-degree bounds. They also check coordinate extraction over `F_101`, the bootstrap sign, challenge-capacity counting, and reverse norm accounting. These checks support the specific algebraic claims; they are not a complete security proof or protocol implementation.

## 3. Findings requiring resolution

### R1 — Blocking concrete-security claim: the stated small-challenge budget does not yield 128 bits under the given proof

**Location:** Table 2, p. 21; Appendix D.4, p. 34; Section 6.1, p. 20.

For multiplication in `Z[X]/(X^64+1)` equipped with coefficient infinity norm, the operator norm of `c` equals `sum_i |c_i|`: every row of the negacyclic convolution matrix is a signed permutation of the coefficient vector, and a sign choice for the input attains that row sum. Thus the stated restrictions `||c||_infinity<=3` and `T=48` imply

`|C| <= sum_{s=0}^{48} [z^s] (1+2z+2z^2+2z^3)^64`

`     = 32256553525754840552958491706176053147137`

`     = 2^134.566716096...`.

This is an upper bound even before imposing pairwise invertible differences or other sampler restrictions. Appendix D.4 includes the term `(2^t-1)/|C|` in its rerandomization error bound. Therefore the smallest numerical value this term could have under the stated restrictions is approximately:

| Witness benchmark | `t=log2(n)` | Best possible exponent for this single upper-bound term |
|---|---:|---:|
| `mN=2^27`, `n=m` | 21 | 113.5667168 bits |
| `mN=2^30`, `n=m` | 24 | 110.5667162 bits |

These are **limits on the numerical certificate obtainable from the paper's stated upper-bound expression**. They are not lower bounds on the actual soundness error, measured security levels, or an attack. Additional polynomial tests, multiple fresh witnesses, extractor failures, multiple cycles, or Fiat-Shamir losses can only add obligations to the claimed certificate. The claim that `u=2` gives at most `2^-128` per-cycle soundness is consequently unsupported by this analysis: `u` only changes the range-proof field challenges, while the algebraic backbone still uses `C`.

To make this single term at most `2^-128` requires `|C| >= (2^t-1)2^128`, approximately `2^149` or `2^152`. Keeping `N=64` and coefficient cap 3, the exact cardinality count first reaches these necessary thresholds at operator-norm budgets 60 and 62, respectively. These are **necessary capacity conditions only**, not proposed secure parameters: unit differences, actual sampler entropy, all other error terms, stable norms, extracted bounds, and lattice security must be recomputed. Alternatives include a tighter analysis exploiting the actual challenge distribution, a different rerandomization mechanism, separate challenge sets for different phases, or soundness amplification with an explicit composition theorem.

### R2 — Blocking reproducibility: no concrete small-challenge sampler or exact prime is specified

**Location:** Section 2.4, p. 6; Table 2 and Table 3, p. 21.

A coefficient bound and an operator-norm upper bound do not define a distribution. The implementation needs an exact support, probabilities or quantified bias, sampling algorithm, cardinality, and proof that all distinct challenge differences are units. Sampling 64 independent coefficients in `[-3,3]` would satisfy the infinity bound but generally violate `T=48`; replacing `T` by an average norm is invalid for the stated worst-case bounds.

The table gives only 70- or 74-bit moduli, and lists `d'=16` in its example. It does not provide the exact prime or an irreducibility/NTT certificate for every row. The short-invertible-element theorem is sensitive to the splitting pattern and exact modulus; it is not implied by the bit length alone. For example, on the full coefficient-cap/l1-budget set, the sufficient Euclidean condition from Lemma 2 would use `||c-c'||_2 <= 24`. With `d'=16` it requires `q > 24^16` to certify every such difference by that condition. This is only a sufficient-condition calculation, not a demonstration of nonunits when the inequality fails.

**Resolution:** publish machine-readable parameter manifests containing `q`, `N`, factorization/transform data, exact challenge sampler, `|C|`, `T`, and the unit-difference certificate. Regenerate lattice estimates and soundness calculations from that manifest.

### R3 — Blocking specification mismatch: the numerical range proof uses extension-field challenges, while the protocol is typed over the base field

**Location:** Section 6.1, p. 20; `u=2` in Table 2, p. 21; Definition 12, Lemma 5, and Figure 5, pp. 27-28.

Figure 5 samples range-proof challenges, multilinear evaluation points, and the final line challenge over `Z_q`. Definition 12 has `r in Z_q^ell_hat` and `u_RP in R_q`. In contrast, the table states that range-proof challenges lie in `F_(q^2)`. Evaluating an `R_q`-coefficient multilinear polynomial at extension-field scalars generally produces an element of

`S = R_q tensor_{F_q} F_(q^u) = F_(q^u)[X]/(X^N+1)`,

not an element of `R_q`. Consequently, one cannot implement `u=2` merely by drawing larger challenges while retaining the types and encodings of Figure 5.

A plausible extension keeps the commitment key and short witnesses over `R_q`, changes side evaluation points to `F_(q^u)`, and changes evaluation claims and the line polynomial to `S`; the coefficient-evaluation identity must then be stated over the extension. The proof, wire format, canonical basis, field modulus, and size accounting must be written for this variant. This review does not assert that this extension is impossible. It is an uninstantiated protocol change needed to obtain the table's claimed range-proof soundness. A base-field reference implementation can implement the printed protocol, but must carry its base-field soundness budget.

### R4 — Theorem hypotheses and concrete extraction error are incomplete

**Location:** Definition 1, p. 5; Theorems 2, 3, and 5, pp. 16, 20, and 27; Appendix D.4-D.5, pp. 32-35.

Being a strong sampling set alone is insufficient for the knowledge-soundness claim as stated. For example, `C={0,1}` is strong. For `k=1`, choose old accumulator witness zero, `f(w)=w`, a nonzero fresh commitment `t_1=A*1`, and send `F=K=0`. When `y_0=1`, the fresh input disappears, and the output has witness zero, commitment zero, and error zero. This occurs with probability `1/2`, although no valid fresh witness exists for the chosen nonzero commitment. The executable toy example uses `q=101` and `A=7`. The same algebra applies componentwise over the manuscript's rings.

This is a counterexample to the **unqualified theorem hypothesis**, not an attack on an actual large challenge set. The repair is to state an explicit knowledge error and require a support large enough relative to the degrees, arities, security parameter, and reduction losses. The proof also needs the standard successful-rewind accounting: freshly resampling a coordinate does not guarantee a distinct challenge or an accepting continuation, and a Schwartz-Zippel error bound is not a posterior statement that a polynomial is zero with probability `1-epsilon` after conditioning on acceptance. A rigorous proof should fix the extracted openings via binding, bound the probability of bad accepting transcripts, and quantify expected extraction time as a function of success probability above the knowledge error.

The actual coordinate-difference algebra, norm inequalities, and binding strategy are consistent; the remaining issue is the security theorem and its concrete loss, not an exhibited failure of those algebraic operations for a sufficiently large admissible challenge set.

### R5 — Unbounded depth requires an additional specified side-accumulator refresh

**Location:** Abstract and introduction, pp. 1-4; Corollary 2 and following sentence, p. 29.

The main accumulator has a stable fold/bootstrap norm cycle. The range-proof accumulator grows additively by `Delta=T(1+gamma+gamma'+k)` per cycle. Corollary 2 establishes a finite-depth parameterization; its final sentence says this side accumulator can be bootstrapped by standard decompositions but gives no protocol, transcript, proof, or concrete parameter and communication analysis for that operation.

Finite-depth accounting itself is consistent. Starting from a terminal honest bound `B_D=D Delta`, backward extraction at boundary `j` has bound `(2D-j)Delta`, at most `2B_D`. This explains the terms `4 rho B_D` and `4 rho' B_D` in Corollary 2. The remaining `8T B'_RP` term of Theorem 5 is dominated since `B'_RP<=2B_D` and `rho'=(2T)^k'` with `k'>=2`. This is not a finding of an erroneous factor in the displayed bound.

**Resolution:** implement a depth-limited profile first, track honest and extracted side norms separately, and enforce the supported depth. Add unbounded operation only with a fully specified side refresh and corresponding composition proof and updated estimates.

### R6 — Application relation, public inputs, final decider, and Fiat-Shamir are separate implementation obligations

**Location:** Definition 5 and R1CS discussion, p. 9; Section 6.1, pp. 20-21.

The declared base statement is a commitment `t`, not an external public input vector or a state transition. The illustrative R1CS witness `(x,w_in,1)` therefore needs an explicit binding to the claimed public `x` and constant coordinate. The generic condition `f(0)=0` does not itself enforce the last coordinate to be one. An implementation must define the chosen relation compiler and its public-input checks, and prove that its encoding is equivalent to the intended application relation. This is not a soundness flaw in the narrower relation that Definition 5 actually states.

For IVC, the implementation must additionally bind program identity, initial state, step continuity, final state, and any claimed step count, and discharge both accumulators at termination. The paper's oracle-call counts are not a recursive-circuit gate count or an instantiation of a Fiat-Shamir theorem. A transcript specification should bind the protocol version, parameters, key, relation, ordered statements, prior accumulator states, all messages, and phase/round labels. Classical-ROM and QROM claims require the corresponding theorem and quantitative loss. Neither zero knowledge nor quantum knowledge soundness follows from a generic Module-SIS estimate.

## 4. Norm and extraction ledger

For `B=1`, the formulas that should drive the parameter generator are:

| Quantity | Value |
|---|---|
| Honest folding output | `gamma' = T gamma + (2k-1)T + 1` or a declared upper bound |
| Fold extraction slack | `rho=(2T)^k` |
| Fold extracted scaled norm | `B_ext=gamma_ext=(2k+1)(2T)^k gamma'` |
| Bootstrap radix | `b=ceil((gamma'+1)^(1/k'))` |
| Honest bootstrap output | `gamma=(2k'-1)T(b-1)` |
| Bootstrap extraction slack | `rho'=(2T)^k'` |
| Bootstrap extracted scaled norm | `gamma'_ext=2k' gamma (2T)^(k'-1) (b^k'-1)/(b-1)` |
| Per-cycle side increment | `Delta=T(1+gamma+gamma'+k)` |
| Honest terminal side norm | `B_D=D Delta` |
| Maximum backward extracted side norm | `2B_D` |
| Combined SIS bound | Maximum of the four expressions in Corollary 2 |

The combined SIS instance uses the **extended** matrix with `m_hat=2^h m` ring columns, not just the original `m`. Its generic coefficient-expanded dimensions are `n_SIS=kappa N`, `m_SIS=m_hat N`. The matrix retains module structure; treating these dimensions in a generic estimator is not a reduction to a uniformly random scalar matrix. The norm supplied to an infinity-norm estimator must be the full `B_sis`, not the honest ternary bound or the stable main-accumulator bound. Deterministic commitments introduce no separate blinding randomness here; adding hiding changes this analysis.

## 5. Implementation decision

Proceed with a versioned experimental reference implementation of the printed base-field protocol, including both terminal relations, exact negacyclic arithmetic, deterministic quotient generation, the honest/extracted norm ledger, and a depth limit. Keep all security-bearing parameter profiles disabled for deployment until R1-R4 are resolved and the estimator runs are reproducible. Specify the extension-field variant separately instead of silently mixing its table with the base-field transcript. The companion implementation specification develops these interfaces and validation requirements.

The strongest supported statement at present is that v4 provides a repaired algebraic backbone and an explicit candidate range-proof composition whose concrete security and production instantiation remain to be completed. Passing algebra tests or obtaining high generic lattice attack costs is not a substitute for that completion.

## 6. Reproduction and sources

Run `python3 check_algebra.py` from this directory. The script uses Python's standard library and writes `algebra-results.json`. `algebra-results.stdout.txt` records the execution used in this review. All calculations are exact integers or finite-field arithmetic except displayed base-two logarithms.

The source-specific claims above come from the supplied v4 PDF. The short-unit interpretation was also checked against Lyubashevsky and Seiler, [Short, Invertible Elements in Partially Splitting Cyclotomic Rings and Applications to Lattice-Based Zero-Knowledge Proofs](https://www.iacr.org/archive/eurocrypt2018/10822333/10822333.pdf), EUROCRYPT 2018. The review does not transplant security statements from earlier ProtogaLattice drafts.
