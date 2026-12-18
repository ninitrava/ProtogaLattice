# ProtogaLattice v4: implementation specification

Status: research implementation specification; no validated 128-bit parameter profile. This specifies the algebraic core of the supplied 35-page manuscript, SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`. Page references below refer to that PDF. The [construction review](../review/review.md) and [parameter audit](../parameters/report.md) determine which claims may accompany an implementation.

The first implementation should reproduce the interactive protocols over the base field and provide an independent terminal verifier. A Fiat–Shamir research mode may implement the transcript schedule below, but its existence does not establish a ROM or QROM theorem. The paper's concrete extension-field range-proof profile remains a separate, incomplete specification. The deterministic Ajtai commitment in Section 2.6 has no blinding randomness; this specification therefore makes no zero-knowledge claim.

## 1. Domains and statement

Let `R = Z[X]/(X^N+1)` and `Rq = R/qR`, with `N` a power of two and `q` an odd prime. Norms are coefficient infinity norms in the basis `1,X,...,X^(N-1)`. A modular coefficient has a canonical unsigned encoding in `[0,q)`. Its centered lift is the unique integer in `[-(q-1)/2,(q-1)/2]`. Integer witness arithmetic and modular relation arithmetic are distinct APIs.

Parameters include a polynomial map `f: Rq^m -> Rq^n` of total degree at most `d`, with `f(0)=0`; a matrix `A` in `Rq^(kappa x m)`; and an extension matrix `Ahat` in `Rq^(kappa x mhat)` whose first `m` columns equal `A`. Here `mhat=2^h m`. Commitments are `Commit(w)=A w mod q`, and `CommitExtended(v)=Ahat v mod q`. There is no opening randomness in the manuscript's commitment.

The initial protocol implementation supports `d>=2`, including the paper's `d=2` and `d=5` cases. Linear maps have zero residual and can later use an explicitly versioned empty quotient representation; do not interpret a negative degree bound as an unsigned integer. Require `m` to be a power of two. Any adapter that pads a smaller witness must specify its zero coordinates, relation and commitment dimensions before deriving the profile.

For `t=ceil(log2 n)`, pad the row list with zero polynomials to length `2^t`. Define `Phi(beta,w)=sum_i pow_i(beta) f_i(w)`. The array order is fixed by the tensor `(1,beta[0]) tensor ... tensor (1,beta[t-1])`, with the last tensor coordinate varying fastest. Consequently `pow_i(beta)=product_j beta[j]^bit_(t-1-j)(i)` for zero-based `i`. Every relation descriptor and test vector must use this order.

The accepted relations are:

| Relation | Public data | Private data and predicate |
|---|---|---|
| Fresh, Definition 5 | `t_j` | `w_j in R^m`, `||w_j||inf <= B`, `A w_j=t_j (mod q)`, `f(w_j)=0` |
| Main accumulator, Definition 5 | `(t_acc,beta,e)` | `w_acc in R^m`, `||w_acc||inf <= gamma`, `A w_acc=t_acc (mod q)`, `Phi(beta,w_acc)=e` |
| Relaxed fresh, Definition 6 | `t_j` | `(w,s)`, `s` a unit in `Rq`, `||s||op <= rho`, `A w=t_j`, `||center(s w)||inf <= B_ext`, `f(w)=0` |
| Relaxed main, Definition 6 | `(t_acc,beta,e)` | Same relaxed opening predicate, with `gamma_ext` and `Phi(beta,w)=e` |
| Range-proof accumulator, Definition 12 | `(t_rp,r,u_rp)` | `v in R^mhat`, `Ahat v=t_rp (mod q)`, `||v||inf <= B_rp`, `MLE(v,r)=u_rp` |

The relaxed relations are extraction interfaces, not alternate acceptance modes for the final decider. In particular, the norm of an extracted `w` need not satisfy the honest bound. Do not divide by a challenge difference and then label the resulting vector short.

For the base-field profile, `r in Fq^(h+log2 m)` and `u_rp in Rq`. The coefficient MLE has an additional `nu=log2 N` coordinates over `Fq`. Its index layout is `(limb bits, witness-index bits, coefficient bits)`, each group most significant bit first. Zero-pad fresh and main witnesses into the first block of the extended vector.

### Application semantics

The base relation in the paper has only a commitment as its public instance. An application descriptor must separately define how public inputs, program identity and state transitions are authenticated. Hashing an intended input into a transcript is not a proof that a hidden coordinate equals it.

The R1CS illustration `w=(x,w_private,1)` on page 9 is not a complete adapter to the ternary `B=1` profile. Arbitrary field elements generally have large centered coefficients. Any decomposition or packing adapter must prove recomposition, digit bounds, public-coordinate consistency and the field-to-ring relation. A constraint setting a constant wire to one conflicts with `f(0)=0` if inserted naively as `u-1=0`. A homogenized relation with an authenticated normalization condition is a possible separate design, but its accumulator and bootstrapping invariants must be specified and proved. The initial implementation accepts only a supplied ring-native map with verified `f(0)=0`; it must not advertise arbitrary R1CS, IVC or public-state semantics until that adapter is completed.

## 2. Parameter validity and unresolved choices

The [manifest template](parameter-manifest.template.json) records paper values and leaves unspecified choices `null`. A production-profile loader must reject missing required fields. Optional integration requirements are conditional: the ring-native opening-decider mode needs neither a public-input adapter nor a separate final-argument backend, and the base-field profile needs no extension polynomial. A research-profile loader may accept a complete toy profile, but its type and wire identifier must explicitly mark it experimental.

Validation must establish:

1. Exact prime `q`, ring degree, factorization/CRT certificate, and all chosen transform constants. For the paper's `N=64,d'=16` case, the stated congruence is `q=33 (mod 64)`. This is a partial splitting into degree-four factors, not a fully split length-64 NTT over `Fq`.
2. Exact finite support `C`, uniform sampler, cardinality, coefficient lifts, operator bound `T`, and a proof that distinct elements have unit differences. A norm cap is not a distribution. For this negacyclic coefficient norm, `||c||op=sum_i |c_i|`; verify the bound against the actual support.
3. Honest cycle bounds, extracted bounds, side-accumulator schedule and the MSIS norm derived below. Check all calculations with unbounded integers, including strict `gamma' < q/2` and any other required no-wraparound bounds.
4. A complete error budget for the actual number of rows, fresh instances, cycles and oracle queries. The rerandomization analysis in Appendix D.4 contains a degree term `2^t-1`. With `N=64`, coefficient cap 3 and `T=48`, even the largest eligible support has at most `2^134.5667` elements. The stated proof therefore cannot certify a `2^-128` folding error for `t=21` or `24` (see the review). Changing only the range-proof field does not repair this condition.
5. Concrete estimator provenance and results for `n_sis=N*kappa`, `m_sis=N*mhat`, norm infinity and the adversarial collision bound. A generic flattened SIS estimate is only an attack-model assessment of the structured matrix.
6. Exact field and extension representations for every message. The paper's use of `F_(q^2)` in Section 6 must not be implemented merely by changing a sumcheck sampler: MLE points, line evaluations, coefficient evaluations, commitments and terminal claims must have compatible types and an accompanying soundness argument. The base-field reference profile uses `Fq` throughout Figure 5 and has a different error budget.
7. Parameter, relation, key, sampler, encoding and transcript version digests. A key or parameter change invalidates every accumulated state.

### Bound derivation

For fresh bound `B=1`, Theorem 2 gives

`gamma_fold = T*gamma + ((2*k-1)*T+1)`.

Choose a certified `gamma' >= gamma_fold`. Set `b=ceil_root(gamma'+1,k_boot)` and require

`gamma >= (2*k_boot-1)*T*(b-1)`.

The template's intended bootstrap arity is `k_boot=2`. A parameter generator must solve both inequalities together; rounding a real-valued fixed point is insufficient. Use exact integer roots.

Set `rho=(2*T)^k`, `rho_boot=(2*T)^k_boot`,

`B_ext = gamma_ext = (2*k+1)*(2*T)^k*gamma'`,

`gamma_boot_ext = 2*k_boot*gamma*(2*T)^(k_boot-1)*sum_(j=0)^(k_boot-1) b^j`.

For the range proof define `Delta=T*(1+gamma+gamma'+k)`. A forward cycle increments the honest side bound by `Delta`; a single reverse extraction may increase its input bound to `B_rp_out+Delta` (Theorem 5). For a declared horizon `D`, Corollary 2 sets `B_D=D*Delta` and uses

`B_sis=max(2*rho*gamma_ext, 2*rho_boot*gamma_boot_ext, 4*rho*B_D+2*T*gamma_ext, 4*rho_boot*B_D+2*T*gamma_boot_ext)`.

Maintain the honest and reverse-extraction schedules separately. Do not apply a forward bound to reverse extraction without the composition argument. The finite-horizon implementation must reject cycle `D+1` before accepting its transcript. The sentence proposing periodic side-accumulator bootstrapping on page 29 does not define a refresh protocol, and there is no such operation in version 1.

## 3. PGL-Fold

Inputs are a main accumulator `(t_0,beta,e;w_0)` of bound `gamma` and ordered fresh pairs `(t_j;w_j)` for `1<=j<=k`. The incoming side state and all input commitments are bound into the cycle context before sampling `delta`.

1. Sample `delta in C`; compute `delta_vec[j]=delta^(2^j)` in `Rq`, `j=0,...,t-1`.
2. Prover constructs `F(X)=Phi(beta+X*delta_vec,w_0)`, checks `F(0)=e`, and sends coefficients `F_1,...,F_t`. No challenge-dependent coefficients may be sent after step 3.
3. Sample `alpha in C`. Set `beta_star=beta+alpha*delta_vec` and `F_alpha=e+sum_(j=1)^t F_j alpha^j`.
4. Let `Y_k=1`, `L_0(Y)=Y_0`, `L_j(Y)=Y_j-Y_(j-1)` for `1<=j<k`, and `L_k(Y)=1-Y_(k-1)`. Construct `H(Y)=Phi(beta_star,sum_j L_j(Y)w_j)`.
5. Prover computes quotient polynomials satisfying `H(Y)-Y_0 F_alpha=sum_(0<=r<=s<k) K_rs(Y) Z_rs(Y)`, where `Z_rs=Y_r(1-Y_s)`. Send the entire ordered coefficient arrays. Verifier enforces total degree at most `d-2` for every quotient.
6. Sample the vector `y in C^k`. Set `c_0=y_0`, `c_j=y_j-y_(j-1)` and `c_k=1-y_(k-1)`.
7. Compute `t_mid=sum_j c_j t_j` and `e_mid=y_0 F_alpha+sum_rs K_rs(y) Z_rs(y)`. The prover alone computes `w_mid=sum_j c_j w_j` in the integer ring and verifies its honest norm bound locally. Output `(t_mid,beta_star,e_mid)` and its private witness.

Step 7 updates a deferred statement. It does not by itself prove that the private folded witness satisfies the accumulator relation. That obligation is discharged by composition and the final decider.

For reproducibility, use an ordered division algorithm over monic versions of the generators `Y_r Y_s-Y_r`, in graded lexicographic monomial order in the `Y` variables alone, with witness-dependent ring values as coefficients and generator pairs `(r,s)` lexicographically ordered. Negate the corresponding quotient when emitting it for `Z_rs`. The verifier accepts any bounded-degree quotient representation that satisfies the resulting protocol; it need not enforce the prover's canonical division algorithm. Syzygies mean the unrestricted quotient vector is not intrinsically unique.

## 4. PGL-Boot

Input is `(t_mid,beta_star,e_mid;w_mid)` with norm at most `gamma'`.

1. Decompose each integer coefficient `a` into `k_boot` signed base-`b` digits by expanding `abs(a)` in ordinary base `b` and multiplying each digit by `sign(a)`. This deterministic convention satisfies `|digit|<=b-1` and `a=sum_j b^j digit_j`. It is an engineering choice within the paper's permitted bound; there are no unbounded carry hints.
2. For each digit vector `v_j`, compute `T_j=A v_j` and `E_j=Phi(beta_star,v_j)`. Add the ghost vector `v_(k_boot)=0`. Let `L_0=Y_0` and `L_j=Y_j-Y_(j-1)` for `1<=j<k_boot`. Build `H(Y)=Phi(beta_star,sum_j L_j(Y)v_j)` and quotient identity `H=sum_j L_j E_j+sum_rs K_rs Z_rs`.
3. Send `T_j,E_j` and the quotients, all before the challenge. Enforce quotient degree at most `d-2`. Check `sum_j b^j T_j=t_mid`.
4. Compute the public integer tuple `D_j=sum_(i=0)^j b^i` and reduce it into `Rq`. Check `e_mid=sum_j b^j E_j+sum_rs Z_rs(D)K_rs(D)`. The correction sign is positive.
5. Sample `y_boot in C^k_boot`. Set `a_j=L_j(y_boot)`, `t_next=sum_j a_j T_j`, and `e_next=sum_j a_j E_j+sum_rs K_rs(y_boot)Z_rs(y_boot)`. Keep `beta_next=beta_star`. Prover computes `w_next=sum_j a_j v_j` and checks its bound `gamma`.

An optimized codec may omit `T_0,E_0` and reconstruct them with the two checks above, since their coefficients are one. This is a separate encoding version; the first reference codec sends all values. Both encodings must generate the same reconstructed mathematical message before transcript absorption. Record actual bytes rather than attributing Table 3 sizes to the unoptimized codec.

## 5. PGL-RP

Use the incoming main witness `w_0`, the intermediate folded witness `w_mid`, the fresh witnesses, and the incoming side witness. The range proof is run after Fold and Boot and is bound to the exact input and intermediate commitments. It does not substitute the post-Boot witness for `w_mid`.

Let `tau_0=ceil(log_3(2*gamma+1))`, `tau_1=ceil(log_3(2*gamma'+1))`, and `h=ceil(log2(tau_0+tau_1))`. The paper requires exact-sum ternary gadget vectors, not simply arbitrary powers of three. A deterministic admissible construction for positive integer bound `G` and `tau=ceil(log_3(2G+1))` is weights `1,3,...,3^(tau-2), G-(3^(tau-1)-1)/2`, with the one-digit case handled as `[G]`. For the generic helper, `G=0` gives an empty gadget of length zero; the cycle profile itself requires positive main bounds. The weights sum to `G`, and their signed subset sums cover `[-G,G]`. Verify coverage conditions and exact integer recomposition. Place the two gadgets in disjoint blocks and pad to `2^h`. This is a specified implementation choice, to be covered by differential tests.

Pack the ternary digit vectors into `d in R^mhat`, zero in unused blocks. Let `ellhat=h+log2 m` and `mu=ellhat+log2 N`. For any extended vector `v`, `MLE(v,r)=sum_b eq(r,b) v_b` over ring entries. Use `z_v=vec(cf(v))` for its coefficient MLE. The fixed layout makes `z_v(r_ring,r_coeff)=<eq(r_coeff,.),cf(MLE(v,r_ring))>`.

The protocol is:

1. Prover sends `t_d=Ahat d`, `u_d=MLE(d,r_0)`, `u_mid=MLE(w_mid,r_0)`, and `u_j=MLE(w_j,r_0)` for `j=0,...,k`, with vectors zero-padded where necessary.
2. Sample `tau in Fq^mu` and `rho in Fq`. Write `tau=(tau_limb,tau_rest)`.
3. Run `mu` rounds of sumcheck with initial claim zero for the sum over the Boolean hypercube of

   `eq(tau,x)*(z_d(x)*(z_d(x)^2-1)+sum_(j=1)^k rho^j*z_j(x)*(z_j(x)^2-1))`

   `+ eq(tau_rest,x_rest)*(rho^(k+1)*(g0(x_limb)*z_d(x)-z_0(x)) + rho^(k+2)*(g1(x_limb)*z_d(x)-z_mid(x)))`.

   Every univariate round polynomial has degree at most four. The verifier checks the degree and `S_i(0)+S_i(1)=claim_i` before sampling that round's field challenge and updating the claim. Use exactly `mu` rounds; no omitted terminal round.
4. Parse the final point as `(r_1,r_2)` with lengths `ellhat,nu`. Prover sends `v_rp=MLE(w_rp,r_1)`, `v_d`, `v_mid`, and `v_j` for `j=0,...,k`. Convert each non-side ring evaluation to its coefficient scalar using the preceding identity. Check the final sumcheck claim against the explicit expression above evaluated at the final point.
5. Sample independent `chi_d,chi_mid,chi_0,...,chi_k in C`. Set

   `w_rp_next=w_rp+chi_d*d+chi_mid*w_mid+sum_(j=0)^k chi_j*w_j`,

   and update `t_rp_next` with the same linear combination of commitments. Set `U_0=u_rp+chi_d*u_d+chi_mid*u_mid+sum_j chi_j*u_j`, `V_1=v_rp+chi_d*v_d+chi_mid*v_mid+sum_j chi_j*v_j`.
6. Prover sends coefficients of `G(X)=MLE(w_rp_next,(1-X)r_0+X r_1)` in `Rq[X]`. Check degree at most `ellhat`, `G(0)=U_0`, and `G(1)=V_1`. Sample `alpha_line in Fq`; update `r_next=(1-alpha_line)r_0+alpha_line*r_1` and `u_rp_next=G(alpha_line)`.

All scalar arithmetic in this reference protocol is over `Fq`. Any version over `F_(q^u)` must define the extended ring `F_(q^u)[X]/(X^N+1)`, how base-ring commitments are embedded, which witnesses remain in the base ring, how evaluation coefficients are represented, the resulting proof bytes, and the binding argument. Such a version has a different parameter and protocol identifier and cannot be activated by an unchecked runtime flag.

### Candidate extension-field lift

The following is a concrete design candidate for closing review finding R3, not an already proved or fully specified variant in the paper. Choose an explicit irreducible monic polynomial `g(Z)` of degree `u` and define `E=Fq[Z]/g(Z)` and `R_E=E[X]/(X^N+1)`. Keep integer witnesses, matrix entries, commitments and small challenges `chi` in the base domain `R`/`Rq`. Thus the integer norm and lattice collision problem need not change merely because evaluations use `E`.

Sample `tau,rho`, every sumcheck challenge and `alpha_line` in `E`. Type MLE points as `E^ellhat`, ring-valued evaluations and coefficients of `G` as `R_E`, and use `cf_E:R_E -> E^N`. The coefficient-MLE identity and scalar sumcheck checks have codomain `E`; the line-polynomial and endpoint equalities hold in `R_E`, equivalently coefficient by coefficient in `E`. Base commitments are embedded only when a mixed-domain operation requires it. Each extension scalar is encoded as `u` canonical base coefficients in the fixed basis `1,Z,...,Z^(u-1)`; every extension-valued ring message consequently has `u*N` base coefficients. No base projection or trace may replace an extension equality.

Before enabling this profile, establish that the base-ring commitment-binding and weak-opening argument authenticate the lifted MLE claims, that the two-stage extraction and line checks remain valid, and that all per-phase error bounds use the correct fields. Verify that restricting points to the base field agrees with the base-field decider and that independent coefficient-wise/reference evaluation agrees at extension points. Provide exact serialized-byte counts. The extension affects evaluation storage and communication; it does not automatically multiply the commitment's module rank or witness dimension. It also does not enlarge the small challenge set used by PGL-Fold.

## 6. Transcript and encoding

The wire schema is a proposed engineering specification, not an encoding supplied by the paper. The interactive implementation records the same ordered events, replacing Fiat–Shamir challenges with verifier randomness.

Use a transcript interface that absorbs `(label, length, bytes)` with fixed ASCII labels, unsigned 64-bit little-endian lengths, explicit list lengths and no implicit concatenation. The manifest must name a cryptographic XOF and its exact domain separation and challenge-conversion procedure. A proposed research instantiation is SHAKE256; this alone supplies no QROM knowledge theorem. Absorb the protocol ID, manifest digest, relation descriptor digest, matrix-generation descriptor digest, application context, cycle index, complete incoming public state and ordered fresh commitments before the first challenge.

| Phase | Absorb/check before challenge | Challenge label and domain |
|---|---|---|
| Fold | Cycle context and all input commitments | `fold/delta`: `C` |
| Fold | `F_1,...,F_t` | `fold/alpha`: `C` |
| Fold | Quotient arrays, degree/count checks | `fold/y`: `C^k` |
| Boot | Derived intermediate state, digit commitments/evaluations, quotient arrays; both reconstruction checks | `boot/y`: `C^k_boot` |
| RP | Derived next main state, exact `(t_0,t_mid,t_j)`, `t_d` and old-point evaluations | `rp/batch`: `Fq^mu x Fq` |
| RP round `i` | Round index and `S_i` coefficients; degree and endpoint checks | `rp/sc/i`: `Fq` |
| RP | All final-point ring evaluations; terminal scalar check | `rp/chi`: `C^(k+3)` |
| RP | Derived side commitment, `U_0,V_1`, `G` coefficients; endpoint/degree checks | `rp/line`: `Fq` |
| Cycle end | Complete output public state and new cycle count | No new challenge |

The four backbone challenge vectors correspond to four paper oracle events; batching challenge bytes into a single XOF request must preserve the declared distribution. Rejection sampling for unbiased field residues is an internal deterministic expansion of that event. A prover retry, transcript reset, new nonce or grinding counter is not authorized by this specification.

Ring coefficients encode as exactly `ceil(bit_length(q)/8)` bytes, least significant byte first, coefficient index increasing. Both 70-bit and 74-bit moduli require 9 and 10 bytes per coefficient, respectively. Reject unused high bits, values `>=q`, wrong counts, trailing data and nonminimal variable-length encodings (none are needed in fixed vectors). Polynomial coefficients are ordered by total degree then lexicographic exponent vector; zero coefficients are explicit. Commitments contain exactly `kappa*N` coefficients.

Integer terminal witnesses use fixed-width signed two's-complement coefficients at the profile's declared width, with checked bounds and no negative-zero ambiguity. A canonical public field element is never decoded through a signed host cast. Parsers enforce exact dimension-derived lengths and allocation limits before allocation.

## 7. Cycle state and terminal decider

Public state is `(profile_id,relation_id,key_id,cycle_count,t_acc,beta,e,t_rp,r,u_rp)`. Private state adds `(w_acc,w_rp)`. Base state uses zero witnesses, zero commitments, `e=0`, `u_rp=0`, an agreed initial `beta` and point `r`; `f(0)=0` is mandatory. The initial point and seed must be in the bound initialization context. State transitions are transactional: parse, check and derive the entire next cycle before committing it to persistent storage. Failure leaves the previous state intact.

`verify_cycle` returns a typed `PendingAccumulator`, not a final proof of the fresh statements. Given terminal openings `(w_acc,w_rp)`, the independent reference decider checks all of:

1. Version, parameters, relation/key identity, counter and configured horizon.
2. Main witness dimensions and canonical integer bounds `||w_acc||inf<=gamma`.
3. `A*w_acc=t_acc (mod q)` and `Phi(beta,w_acc)=e`.
4. Side witness dimensions and `||w_rp||inf<=cycle_count*Delta` for an honest forward profile.
5. `Ahat*w_rp=t_rp (mod q)` and `MLE(w_rp,r)=u_rp`.
6. Initialization, ordered transcript/state continuity and any separately specified application-level statement binding.

The opening decider reveals witnesses and is not succinct. A zero-knowledge or succinct terminal argument is a separate backend that must prove precisely these predicates and include its own assumptions, soundness loss, proof bytes and verification costs. There is no always-accepting placeholder backend. The base API returns `Unsupported` for side refresh, arbitrary field-native adapters, IVC, and final compression until those protocols are supplied.

## 8. Required interfaces

```rust
// Schematic contracts; this document does not supply compiled Rust code.
struct ParameterSet { /* complete manifest, validated certificates */ }
struct ValidatedParameters(ParameterSet); // constructor checks every obligation
struct MainInstance { commitment: Commitment, beta: Vec<Ring>, error: Ring }
struct RangeInstance { commitment: Commitment, point: Vec<Fq>, value: Ring }
struct PublicState { ids: ContextIds, cycles: u64, main: MainInstance, range: RangeInstance }
struct PrivateState { main: IntegerWitness, range: ExtendedIntegerWitness }
struct PendingAccumulator { state: PublicState }

trait Relation {
    fn descriptor_digest(&self) -> Digest;
    fn evaluate_rows(&self, witness: &RingWitness) -> RowStream;
    fn evaluate_weighted(&self, beta: &[Ring], witness: &RingWitness) -> Ring;
    fn expand_affine(&self, affine: &AffineWitnessMap) -> MultivariatePolynomial;
    fn check_zero(&self) -> Result<(), RelationError>;
}
trait CommitmentKey {
    fn descriptor_digest(&self) -> Digest;
    fn extended_column(&self, index: u64) -> ColumnStream;
    fn commit(&self, witness: &IntegerWitness) -> Commitment;
    fn commit_extended(&self, witness: &ExtendedIntegerWitness) -> Commitment;
}
fn prove_cycle(params: &ValidatedParameters, relation: &impl Relation,
               public: &PublicState, private: &PrivateState,
               fresh: &[FreshWitness], transcript: &mut Transcript)
    -> Result<(CycleProof, PublicState, PrivateState), ProverError>;
fn verify_cycle(params: &ValidatedParameters, relation_id: Digest,
                public: &PublicState, fresh: &[Commitment], proof: &[u8])
    -> Result<PendingAccumulator, VerificationError>;
fn decide_openings(params: &ValidatedParameters, relation: &impl Relation,
                   terminal: &PendingAccumulator, openings: &TerminalOpenings)
    -> Result<AcceptedStatement, VerificationError>;
```

Large-vector APIs must support streaming and checked indexing; the vector syntax above is mathematical. Runtime errors distinguish malformed encoding, unsupported profile, invalid equation, exceeded bound and exhausted resources. Verifier errors reveal only public information. Prover diagnostics must not print witnesses, digit vectors or secret-dependent traces.
