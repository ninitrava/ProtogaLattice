# Integrating SuperNeo encoding with ProtogaLattice v4

SuperNeo's coefficient packing can be used for ProtogaLattice commitments and short witnesses. Its full ring-valued linear evaluations also support the ring coefficients used in PGL-Fold. What it does not supply by itself is a native polynomial relation over `Rq` equivalent to an arbitrary field R1CS/CCS relation. That additional relation reduction is essential. There are two concrete directions: a field-sumcheck adapter retaining full ring evaluation claims, or an explicit automorphism-orbit lift that preserves the nonlinear PGL backbone but has substantial overhead.

The first direction is the better candidate for an efficient implementation, subject to a fixed-relation/transcript composition theorem. The second gives an algebraically explicit feasibility construction, not a practical parameter recommendation. Neither repairs the independent parameter and soundness issues in the v4 review.

## Sources and scope

The analysis uses the supplied PGL v4, SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`, especially Definition 5 and the field-native discussion on page 9, Figures 2/3/5, and the reviewed [implementation specification](../../review-protogalattice-v4-20261215/implementation/specification.md).

The current [SuperNeo author PDF](https://www.microsoft.com/en-us/research/wp-content/uploads/2026/10/Neo-and-SuperNeo.pdf), corresponding to ePrint 2026/242, is pinned at SHA-256 `a47a58a164d22515c982bf2da5ffaee87a9cddd0e5dbec9f37f248b1f29bb447`. Relevant material is Definitions 13–15 and Theorems 8–11, PDF pages 22–26. The [Cyclo PDF](https://opencryptology.org/2026/359.pdf), SHA-256 `4e82fee95fa683f9e245a5773c83415d2ee64eed40680f401948a01e6b2880e3`, supplies the field-to-linear-relation route in Section 2.6 and Section 7. These are the versions actually inspected; the word “current” does not silently substitute another revision.

[Source provenance](../source/provenance.json) is retained; the source PDFs are linked above and their extracted text is not distributed in this repository. The companion [exact checks](check_integration.py) verify the algebraic identities and counterexamples below in a small cyclotomic quotient; they do not prove an integrated argument secure.

## 1. What SuperNeo packing preserves

Write `F=Fq` and `Rq=Fq[X]/(X^N+1)` with `N` a power of two. Divide a vector `z in Fq^(Ns)` into blocks and define

`Pack(z)_j = sum_(r=0)^(N-1) z_(jN+r) X^r`.

This is an `Fq`-linear bijection, not an NTT encoding. The centered coefficient norm of `Pack(z)` equals the centered infinity norm of the scalar vector. It works for PGL's partially split cyclotomic ring; no fully split NTT or replacement modulus is required for this identity.

For `a in Fq^N`, the power-of-two transform is

`Trans(a)=(a_0,-a_(N-1),...,-a_1)`.

Then `ct(Emb(Trans(a))*Emb(b))=<a,b>`. Applying this to blocks of each row of a field matrix `M` gives a ring matrix `Mbar` with

`ct(Mbar*Pack(z))=M*z`.

A field/extension MLE point `r` gives the full ring evaluation `y=MLE(Mbar*Pack(z),r)`. SuperNeo Theorems 10 and 11 show that for ring coefficients `c_i in Rq`,

`W_star=sum_i c_i Pack(z_i)`,

`t_star=sum_i c_i A Pack(z_i)=A W_star`,

`y_star=sum_i c_i y_i=MLE(Mbar W_star,r)`.

Taking its constant term recovers `MLE(M z_star,r)` for `z_star=Pack^-1(W_star)`. In general, `z_star` is not a scalar linear combination of the original field witnesses: multiplication by a ring challenge mixes the packed coefficient coordinates. This is compatible with a folded accumulator that stores the decoded mixed witness. It must not be interpreted as a coordinatewise field fold with the same ring coefficient.

In particular, the randomized PGL accumulator coefficient `c_0=y_0` presents no obstacle to this full-evaluation identity. The issue is retaining the complete `y_i`, not forcing `c_0=1`.

### Extension-field relations

For a relation field `B/Fq` of degree `delta`, SuperNeo fixes a basis, flattens each `B` element into `delta` base coefficients, and packs the resulting vector into `Rq^(delta*n/N)`. Its transformed matrix entries can lie in `R_B=B[X]/(X^N+1)`; common-extension evaluation values lie in `R_A` as specified in Theorems 10 and 11. The committed witness remains a base-ring vector. Changing the relation field does not alone change the integer witness norm: that norm is imposed on the flattened base coefficients.

PGL's current `f:Rq^m->Rq^n` interface does not automatically accept an `R_B`-valued polynomial map. An integration must either flatten the relation equations into base-field coordinates, or explicitly generalize the backbone and its proof to the larger codomain.

## 2. What cannot be substituted directly

Constant-term extraction is `Fq`-linear but is not `Rq`-linear. For example,

`ct(X*X^(N-1))=-1`, whereas both `ct(X)` and `ct(X^(N-1))` vanish when `N>1`.

Thus folding only scalar evaluations `ct(y_i)` discards information needed after multiplying by a ring challenge. One must retain the full ring evaluations before applying `ct` to the final result.

Likewise, an R1CS row becomes

`ct(Mbar_L W)_i * ct(Mbar_R W)_i - ct(Mbar_O W)_i = 0`,

not the ring equation `(Mbar_L W)_i*(Mbar_R W)_i-(Mbar_O W)_i=0`. The latter can reject valid field rows: full evaluations `(1,X,0)` have valid constant-term relation `1*0-0=0`, while the ring product relation evaluates to `X`.

This is more than a notational omission. Ordinary polynomials over a product ring act independently in each CRT component. Coefficient projection may mix components and therefore need not be representable by such a polynomial in the packed variables. For example, in `F17[X]/(X^4+1)`, `2` is a root. The inputs `0` and `X-2` agree in the CRT component at `X=2`, but their constant terms are `0` and `-2`. No polynomial in one ring variable with fixed ring coefficients can equal the constant-term map on both inputs in every component.

This argument rules out the naive native-polynomial substitution. It does not rule out an interactive reduction, auxiliary committed data, or a larger native polynomial relation.

## 3. Shortness is still a separate requirement

Packing preserves a norm; it does not make arbitrary field elements small. A generic `Fq` vector packed directly into coefficients can have norm `(q-1)/2`, which is incompatible with PGL's concrete ternary fresh-witness profile `B=1`.

For arbitrary logical field witnesses, first choose a digit representation, authenticate the digit bounds, and express recomposition in the relation reduction. Balanced ternary coordinates can satisfy `B=1`, but require roughly `ceil(log_3 q)` digits per base-field scalar. The exact length depends on the exact prime. It is 44 or 45 for 70-bit primes and 47 for 74-bit primes. A length-`L` base-field witness then needs about `ceil(L*tau/N)` ring elements after packing, rather than `L/N`. For a degree-`delta` relation field, the base-coordinate factor is `delta` before digit decomposition.

The logical witness, digit witness, packed committed witness and decoded folded witness must have separate types. The recomposition map is a specified public linear map on base coefficients. No reduction may silently equate “ternary scalar coordinates” with unrestricted field values. The PGL benchmark `mN` counts committed scalar coefficients, not necessarily logical field elements of the original application.

## 4. Efficient candidate: field sumcheck followed by authenticated ring evaluations

A concrete adapter can follow this sequence:

1. Encode bounded base-field coordinates, or authenticated digits, into `W=Pack(z)` and commit to `W` with PGL's Ajtai key. Bind public inputs, the program/relation and the decomposition convention before sampling challenges.
2. Run the polynomial-constraint sumcheck over the field or a specified extension. The nonlinear field R1CS/CCS work remains in the field.
3. Use transformed public matrices and the SuperNeo evaluation identity to produce full ring-valued terminal claims `y_j=MLE(Mbar_j W,r)`; verify the scalar sumcheck relation using `ct(y_j)`.
4. Accumulate and eventually authenticate the full ring-linear terminal claims together with the original commitment opening. Apply PGL's tight/relaxed norm interface to the same committed witness, with any additional committed messages included in the bounds.

This is consistent with the direction identified by PGL page 9 and Cyclo Section 2.6. It is not yet a complete PGL integration. In particular, PGL Definition 5 fixes one polynomial map `f` and one commitment key. The row functional `L(r)` and terminal target `y` produced by a new sumcheck depend on fresh public challenges. One cannot silently use a different `f_r(W)=L(r)W-y` for each input or cycle.

Three ways to resolve that interface are possible, but each requires a concrete construction:

| Integration interface | Required work |
|---|---|
| Fold committed special-sound transcripts, as suggested by PGL page 9 | Specify every message, challenge dependency, commitment and public statement; prove the claimed extension to the actual sumcheck adapter and tight/relaxed openings |
| Compile a fixed universal transcript relation | Treat challenges, targets and application inputs as authenticated variables with canonical encoding; specify digitization for large transcript scalars, constant-wire handling, degree and witness overhead |
| Use a dedicated accumulator of changing linear evaluation claims | Specify how claims at different points are combined, how their functionals are authenticated and what the terminal decider proves; adapt the composition theorem rather than changing `f` implicitly |

Appending `[A;L(r)]` to a commitment matrix solves only a fixed common-`r` batch at the algebraic level. It does not provide a fixed uniform Ajtai key for successive challenge-dependent rows. It also requires a binding analysis for the structured appended rows and a canonical target interface.

If the field adapter reduces everything to a linear ring relation, bootstrapping its nonlinear cross terms becomes unnecessary for that terminal relation. This may lead to a useful design, but it can also remove the particular benefit of PGL's high-degree algebraic backbone. Compare complete prover, verifier and transcript costs before claiming an advantage over SuperNeo/Cyclo themselves.

## 5. Explicit alternative: an automorphism-orbit lift

The following construction establishes an algebraically concrete route into an ordinary `Rq`-polynomial relation. It is a research construction requiring a commitment/composition proof, and its overhead is large. It is included to distinguish a genuine integration obstacle from an impossibility claim.

Assume `N` is a power of two and `q` is odd. For each odd `a` modulo `2N`, let `sigma_a(X)=X^a`. These are automorphisms of `Rq`, act by signed permutations on integer coefficients, and preserve coefficient infinity norms. The group has `N` elements. For any `v in Rq`,

`ct(v)=N^-1 sum_(a odd mod 2N) sigma_a(v)`.

Consequently, the coefficient of `X^r` in `w_j` is

`D_(j,r)(U)=N^-1 sum_a sigma_a(X^-r) U_(a,j)`

when `U_(a,j)=sigma_a(w_j)`. Unlike `ct` on a single packed variable, `D` is an ordinary `Rq`-linear polynomial in the enlarged independent variables `U`.

### 5.1 Native relation

Let `P:Fq^L->Fq^R` be a polynomial relation of total degree `d` with `P(0)=0`; assume `L=Ns` after explicit padding. Set `w=Pack(z)` and enlarge the fresh witness to

`U=(sigma_a(w))_a in Rq^(Ns)`.

Define the native polynomial map `fhat(U)=P(D(U))`. It has degree at most `d`, and `fhat(0)=0`. For a valid orbit tuple, every coordinate `D_(j,r)(U)` is a constant ring element, and `fhat(U)=0` is equivalent to `P(z)=0`.

One can also pack the output equations: set `fhat_b(U)=sum_(r=0)^(N-1) X^r P_(bN+r)(D(U))`, padding the last block. On a valid fresh orbit tuple the summands are constants, so the resulting ring equality is equivalent to all `N` field equations. This reduces the number of native output rows to `ceil(R/N)` without increasing the degree. Off the orbit subspace these outputs are simply ring polynomials; they define the relaxed main relation in the usual PGL way.

For a relation over an extension `B/Fq`, first flatten its equations using the fixed basis and multiplication structure constants into `Fq`-polynomials. Their degree stays at most `d`, but the number of scalar coordinates and equations grows. Directly feeding `B` coefficients into `fhat` would change the codomain and is outside this construction.

### 5.2 Authentication of fresh orbit tuples

Sample one base commitment matrix `A in Rq^(kappa x s)` and set `A_a=sigma_a(A)`. The commitment to an arbitrary enlarged witness is the tuple

`Com_orbit(U)=(A_a U_a)_a`.

For a fresh packed witness commitment `t=A w`, require the public tuple `T_a=sigma_a(t)`. It need not be sent redundantly: the verifier can derive it before the fold.

Suppose tight bounded openings `U_a` to this tuple have been extracted. Applying `sigma_a^-1` to `A_a U_a=T_a` gives

`A sigma_a^-1(U_a)=t`.

The vector `sigma_a^-1(U_a)` has the same norm bound as `U_a`. Under ordinary bounded-opening MSIS binding, all these openings equal the opening in the identity block. Therefore `U_a=sigma_a(U_1)`, and the extracted fresh vector is a genuine orbit tuple. This converts the native statement `fhat(U)=0` into the intended field statement `P(z)=0`.

The fresh-orbit check is thus enforced by the public derived-commitment relation and tight extraction, not by inserting a non-polynomial automorphism equality into `fhat`.

### Public inputs and a constant wire

The enlarged coordinate maps `D_(j,r)` are fixed `Rq`-linear forms, so public input binding can be made explicit in this candidate. Include public-input coordinates among the source variables and append their `D` forms as deterministic rows of the block commitment key, with the corresponding public values as targets. For digit-encoded public inputs, append the fixed linear recomposition of their digit-coordinate forms instead. Different public values change the instance targets, not the polynomial map or the key rows.

For a field relation with constant terms, introduce a field variable `h` and homogenize to a fixed positive degree `d`: replace `P(z)=sum_alpha c_alpha z^alpha` by `P_h(z,h)=sum_alpha c_alpha z^alpha h^(d-|alpha|)`. Append the linear coordinate form `D_h` to the commitment key and require its fresh-input target to equal one. This yields `fhat(0)=0` for the ghost witness while forcing `h=1` on extracted fresh inputs. It does not impose `h=1` on every accumulator: the appended targets are folded and bootstrapped with the other commitment components, and the main accumulator relation uses the homogeneous polynomial and its error.

These fixed deterministic rows do not weaken the ordinary collision reduction, because the random block equations remain present. They add one ring-valued target per public coordinate or recomposition constraint, plus the normalization target; account for these rows in every commitment, message and decider. The resulting commitment scheme remains an explicitly structured variant requiring the same relaxed-binding/composition proof as the orbit blocks. This specifies a concrete way to handle public values and the zero witness in this candidate; it is not supplied by the unchanged v4 commitment definition.

### 5.3 Folding does not preserve the orbit, and need not

With arbitrary ring coefficients `c_i`, a common-coefficient PGL fold gives `U_a^star=sum_i c_i sigma_a(w_i)`. Usually this is not `sigma_a(sum_i c_i w_i)`, because the latter contains `sigma_a(c_i)`.

The proposed construction does not assert orbit closure. After the first fold, the main accumulator is an arbitrary enlarged witness `U` for the native polynomial map `fhat`. It retains all `N` commitment blocks independently. PGL's polynomial identity and randomized-accumulator update apply to this enlarged witness exactly as algebraic operations; the side range proof and final decider cover every block. At backward extraction, the previous main accumulator is recovered in the enlarged language. Only fresh inputs carry the additional public relation `T_a=sigma_a(t)` needed to recover an original field witness.

It would be incorrect to discard the independent blocks after folding and reconstruct them as automorphisms of the identity block. It would also be incorrect to change the challenges to `sigma_a(c_i)` while citing the unmodified PGL extractor. Neither modification is part of this proposal.

### 5.4 Bootstrapping, range proofs and binding

PGL-Boot decomposes every coefficient of the enlarged arbitrary witness. Since `fhat` is an ordinary polynomial map and `fhat(0)=0`, its ghost witness and nonlinear correction identities still apply. The integer norm bounds for a single coordinate need not gain a factor `N`: each fresh automorphism is a signed permutation, and the subsequent fold has the same operator-norm bound coordinatewise. The total witness length, commitment dimension and proof work do grow.

The range proof uses an extended base matrix `Ahat` and the derived family `sigma_a(Ahat)`, with each block's first `s` columns equal to `sigma_a(A)`. Pack all main blocks before all auxiliary blocks, or specify an equivalent public permutation, so the extended-key prefix condition is exact. Apply the range and coefficient-MLE predicates to the whole enlarged witness. The final decider must verify every block commitment and the enlarged main and side relations.

This key is correlated and block diagonal, not a uniformly sampled dense matrix of the larger dimensions. A nonzero collision vector has a nonzero block `v_a` with `sigma_a(A)v_a=0`. Applying the inverse automorphism gives `A v'=0` for `v'=sigma_a^-1(v_a)`, which is nonzero and has exactly the same coefficient norm. This provides a direct ordinary-binding reduction without treating the blocks as independent random keys. The relaxed-binding and range-proof collision reductions must be written with the same block structure and automorphism action on the scalar factors. The norm is preserved by each automorphism, but this observation is not a substitute for the complete reduction-of-knowledge composition theorem.

Accordingly, do not feed a fictitious uniform matrix of rank `N*kappa` into lattice-estimator and claim that the lift gained `N` times the security. Its relevant collision problem reduces to the original underlying key dimensions and the actual extracted norm bound. Rerun the full parameter analysis for the new protocol and message schedule.

### 5.5 Cost and viability

For a packed witness of `s` ring elements, the orbit witness has `Ns` ring elements. A main commitment grows from `kappa` to `N*kappa` ring elements once folding destroys orbit redundancy. The RP side witness grows by the same factor; its MLE dimension increases by `log2 N`. For PGL's `N=64`, this is a factor 64 in those witness/state components, before other auxiliary data. Fresh commitments can still be transmitted once because their orbit copies are publicly derivable, but this saving does not persist in the running accumulator.

For example, the reviewed `kappa=54`, 74-bit profile has a bit-packed single commitment of `54*64*74/8=31,968` bytes. Its orbit accumulator commitment alone would be `2,045,952` bytes, before beta, error, RP state or proof messages. These are formula-based counts, not a benchmark. The construction largely forfeits SuperNeo's witness packing advantage and is therefore a feasibility fallback, not the preferred architecture.

## 6. Required integration specification

Whichever route is chosen, a complete implementation contract must fix:

1. The source field relation, public inputs and normalization condition; how `f(0)=0` and the zero ghost witness coexist with a public constant wire.
2. Field basis, coefficient ordering, packing padding, digit decomposition, transformed matrices and all field/ring inclusions.
3. The actual folded witness semantics, particularly ring-induced coordinate mixing and the distinction between tight witnesses and relaxed weak openings.
4. Whether full ring evaluation claims are deferred, and the exact fixed relation or transcript relation that authenticates challenge-dependent claims across cycles.
5. Main and RP commitment keys, layouts, extra witness coordinates, degree bounds, all terminal equations and the extraction theorem for the selected adapter.
6. Exact challenge distributions and composed error bounds. SuperNeo packing does not enlarge PGL's small challenge set or repair the rerandomization error budget identified in the v4 review.
7. Final-decider obligations and the distinction between an opening decider, a zero-knowledge final argument and IVC. Neither packing nor an evaluation-homomorphism lemma supplies the other layers.

The next useful engineering step is a small base-field reference adapter with deterministic packing tests, full ring terminal evaluations and explicit input binding, followed by a theorem-level choice of its accumulator interface. Large-profile optimization and security claims should follow that choice, since it determines the actual witness length, relation degree, memory and MSIS instance.

## Validation performed

Run `python3 check_integration.py` in this directory. The saved [results](algebra-results.json) cover 250 deterministic exact cases over `F17[X]/(X^4+1)` and 20 over `F97[X]/(X^64+1)`. The second ring has the same `q=33 (mod 64)` partial-splitting congruence as the reviewed profile, but is a deliberately insecure small-modulus test ring. The checks cover the transformed inner-product identity, full ring evaluation homomorphism, coefficient recovery from automorphism orbits, automorphism composition/multiplication, derived-key kernel conversion with norm preservation, and valid/invalid field relations under the lifted polynomial. They also exhibit failure of orbit closure under common ring-coefficient folding and the CRT obstruction to a naive constant-term polynomial in the fully split four-dimensional example. These checks support the stated algebraic claims; no prover, extractor, benchmark or cryptographic composition theorem was implemented.
