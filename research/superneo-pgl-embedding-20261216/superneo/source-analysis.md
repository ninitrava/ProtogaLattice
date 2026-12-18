# SuperNeo encoding and its exact interface with ProtogaLattice

## Source and conclusion

This analysis uses Wilson Nguyen and Srinath Setty, *Neo and SuperNeo: Post-quantum folding with pay-per-bit costs over small fields*, ePrint 2026/242, obtained from the [Microsoft Research publication page](https://www.microsoft.com/en-us/research/publication/neo-and-superneo-post-quantum-folding-with-pay-per-bit-costs-over-small-fields/) and its [author-hosted PDF](https://www.microsoft.com/en-us/research/wp-content/uploads/2026/10/Neo-and-SuperNeo.pdf). The downloaded PDF has 60 pages, SHA-256 `a47a58a164d22515c982bf2da5ffaee87a9cddd0e5dbec9f37f248b1f29bb447`, and embedded creation date 2026-09-03. It is the version currently linked by the author institution, checked on 2026-12-16. Direct access to the ePrint endpoint failed, so this is not a claim that no newer ePrint revision exists. The older Neo paper, ePrint 2025/294, is not the source of the definitions below. All page numbers below are PDF page numbers.

**Conclusion.** SuperNeo's witness packing can be used directly with ProtogaLattice's ring `R_q=F_q[X]/(X^64+1)` and its coefficient-norm Ajtai commitments. It is a bijective, norm-preserving coefficient representation, with no NTT or splitting requirement. Its full ring-valued matrix-evaluation claims also fold correctly under nonconstant ring challenges. However, the packing is not a multiplicative encoding of field vectors, and taking a constant coefficient is not ring-linear. Thus the encoding alone does not turn an arbitrary field polynomial relation into the low-degree polynomial map over `R_q` required by ProtogaLattice's algebraic backbone. The missing layer is a relation reduction or an explicitly proved relation compiler; this is distinct from the valid witness encoding.

## 1. Fields, rings, and dimensions

Definition 1, p. 18, distinguishes:

- Base field `F=F_q`, with prime `q`.
- Native relation field `L=F_(q^tau)`.
- Sumcheck challenge field `K=F_(q^nu)`.
- Common ambient field `A=F_(q^lcm(tau,nu))`, with fixed compatible embeddings of `L` and `K`.

For each coefficient field `B`, define `R_B=B[X]/(Phi(X))`, where `Phi` is a cyclotomic polynomial of degree `N`. This note uses `N` for ring degree to avoid confusion with ProtogaLattice's relation degree; SuperNeo uses `d` for ring degree. The same polynomial `Phi` defines the compatible inclusions `R_F -> R_L -> R_A` and `R_F -> R_K -> R_A`.

These are coefficient-field extensions. They do not identify the native relation field with an NTT factor of `Phi`. They also do not require `R_F`, `R_L`, or `R_A` to be fields. In particular, ProtogaLattice's partially split `X^64+1` is an admissible algebraic domain for the embedding and evaluation identities.

Suppose `B/F` has degree `delta`, a fixed ordered basis `(beta_1,...,beta_delta)`, and a native vector has length `n`. Packing into `s` ring entries requires `delta*n=N*s`. If padding is necessary, Remark 1, p. 19, pads `n` to a multiple of `N/gcd(N,delta)`. For matrix-evaluation claims, the row count is a power of two, or is padded before defining the multilinear extension. These are separate dimension conditions.

## 2. Exact embedding, inverse, and norm

Definition 13, pp. 22-23, defines the coefficient embedding

`Emb_B(a_0,...,a_(N-1)) = sum_(j=0)^(N-1) a_j X^j in R_B`.

Its inverse is coefficient extraction in the canonical degree-`<N` representative. Vector and matrix versions apply the same map to consecutive blocks of `N` entries.

Definition 14, p. 23, writes each native entry as

`z_i = sum_(j=1)^delta z_(i,j) beta_j`, with `z_(i,j) in F`,

and defines

`Flat_B(z)=(z_(1,1),...,z_(1,delta),...,z_(n,1),...,z_(n,delta)) in F^(delta*n)`,

`Pack_B(z)=Emb_F(Flat_B(z)) in R_F^s`.

The inverse is exact: extract and concatenate all ring coefficients, regroup them into blocks of `delta` base-field entries, and reconstruct each native entry using the fixed basis. Both directions are `F`-linear, and `Pack_B` is a bijection. For `B=F`, flattening is the identity; this is just consecutive coefficient packing. For `B=L`, the ring commitment still has coefficients in the base field `F`; its witness dimension is `tau*n_L/N`, not `n_L` ring entries over `L`.

Definition 3, p. 19, measures a base-field element by its centered integer representative, and a ring element by the maximum centered coefficient magnitude. Consequently,

`||Pack_B(z)||_infinity = ||Flat_B(z)||_infinity`.

This equality is literal: packing neither mixes nor rescales the flattened coordinates. For extension-field witnesses, the norm is relative to the chosen `F`-basis; it is not an unspecified intrinsic norm on `L`. Changing that basis can change smallness. An arbitrary field witness can still have coordinates near `q/2`; the encoding does not make it ternary. ProtogaLattice's `B=1` benchmark applies only when the flattened base coordinates are ternary, or after an additional constrained digit representation.

The construction is therefore already compatible with ProtogaLattice's storage domain: a length-`64m` base-field vector becomes exactly `m` ring entries in `F_q[X]/(X^64+1)`, with the same coefficient infinity norm. No change to a fixed-size commitment matrix is needed if this merely supplies the intended coefficient interpretation of its existing opening.

## 3. The constant-term inner-product identity

The evaluation interface requires more than coefficient packing. Lemma 5, p. 23, defines the symmetric matrix

`T_(i,j)=ct(X^(i+j) mod Phi(X))`, for `0<=i,j<N`.

For a cyclotomic polynomial, the constant coefficient is `+1` or `-1`. The relevant anti-triangular submatrix therefore has determinant a unit, giving `det(T)=+1` or `-1`. Thus `T` remains invertible after extending the coefficient field. This argument does not require `Phi` to be irreducible or fully split.

For any `a,b in B^N`, Lemma 6, p. 24, gives

`ct(Emb_B(T_B^(-1) a) * Emb_B(b)) = <a,b>`.

Indeed, for `v=T_B^(-1)a`, the left side is `v^T T_B b=a^T b`, using symmetry. This is a bilinear pairing identity; it is not a ring-isomorphism statement about the original field vectors.

### Specialization to ProtogaLattice

For `Phi=X^N+1`, the matrix `T` has `T_(0,0)=1`, `T_(i,N-i)=-1` for `1<=i<N`, and all other entries zero. Hence `T^(-1)=T`, and the transform is

`Trans_F(a_0,...,a_(N-1))=(a_0,-a_(N-1),...,-a_1)`.

Thus a row block `a` is encoded as

`a^vee(X)=a_0-sum_(j=1)^(N-1) a_(N-j) X^j`,

and for `b(X)=sum_j b_j X^j`,

`ct(a^vee(X)b(X) mod (X^N+1))=sum_j a_j b_j`.

The transform touches the public matrix or query coefficients, not the packed secret witness. For `X^64+1`, it is only a signed permutation and preserves the number of nonzero base coefficients. No transform roots need to be chosen.

## 4. Native extension fields and arbitrary matrix products

Definition 15, p. 24, specifies the extension-field transform carefully. For `a=(a_1,...,a_n) in B^n`, first form the `B`-valued list

`a tensor beta = (beta_1 a_1,...,beta_delta a_1,...,beta_1 a_n,...,beta_delta a_n)`.

Partition that list into `s=delta*n/N` blocks `u_j in B^N`, apply `T_B^(-1)` to each block, and concatenate. This is `Trans_B(a) in B^(N*s)`. Unlike the witness flattening, this row transform contains the basis elements themselves as coefficients in `B`.

Theorem 8, pp. 24-25, establishes

`ct(<Emb_B(Trans_B(a)), Pack_B(z)>)=<a,z> in B`.

The proof expands `z_i=sum_j z_(i,j)beta_j`: each block inner-product identity recovers terms `(beta_j a_i)z_(i,j)`, whose sum is `a_i z_i`. For a matrix `M in B^(r x n)`, apply this rowwise and define

`M_hat=Emb_B(Trans_B(M)) in R_B^(r x s)`.

Theorem 9, p. 25, is then

`ct(M_hat Pack_B(z))=Mz in B^r`.

This handles general matrices, not only repeated SIMD blocks. It also explains why the full ring result is auxiliary: only its constant coefficient is the desired matrix product, and its other coefficients are generally nonzero.

## 5. Evaluation homomorphism: what commutes with a ring challenge

For fixed `M`, let `h=M_hat Pack_B(z) in R_B^r`, with `r` a power of two. At a row-evaluation point `a in K^(log2 r)`, define the **full ring-valued claim**

`y=MLE(h,a)=sum_(b in {0,1}^(log2 r)) eq(a,b) h_b in R_A`.

Theorem 10, p. 25, proves coefficientwise evaluation compatibility:

`cf(y)_j=MLE(cf(h)_j,a)` for every coefficient `j`,

and in particular `ct(y)=MLE(Mz,a) in A`.

The equality follows because each evaluation weight lies in the constant coefficient field `K`, embedded in `R_A`. It scales every coefficient uniformly.

Theorem 11, p. 26, then permits **nonconstant** challenges `rho_i in R_F`. For packed witnesses `W_i=Pack_B(z_i)` and claims `y_i=MLE(M_hat W_i,a)`, set

`W_star=sum_i rho_i W_i`,

`y_star=sum_i rho_i y_i`.

The correct invariants are

`M_hat W_star=sum_i rho_i M_hat W_i`,

`y_star=MLE(M_hat W_star,a)`,

`ct(y_star)=MLE(M z_star,a)`, where `z_star=Pack_B^(-1)(W_star)`.

An Ajtai commitment and an aligned public-input projection also commute with these combinations if they are `R_F`-module homomorphisms. This is exactly the homomorphism needed for the linear evaluation accumulator. It is stronger than merely commuting with base-field scalars, and should not be understated.

The caveat is **which object is linear**:

| Object or map | Linearity actually available |
|---|---|
| `Pack_B:B^n -> R_F^s` | `F`-linear bijection |
| `W -> M_hat W` | `R_F`-linear, with output in `R_B^r` |
| `h -> MLE(h,a)` | `R_A`-linear on the lifted module, hence `R_F`-linear |
| `y -> ct(y)` | `A`-linear as a coefficient map; generally not `R_F`-linear |
| `z -> z_star=Pack_B^(-1)(sum_i rho_i Pack_B(z_i))` | Induced ring action on flattened coordinates, not ordinary coordinatewise multiplication by a field scalar |

For `B=F`, multiplication by `rho` acts on each coefficient block through its negacyclic multiplication matrix `Rot(rho)`:

`Flat_F(z_star)=sum_i (I_s tensor Rot(rho_i)) Flat_F(z_i)`.

For `B=L`, the same formula holds on `Flat_L(z_i)`, followed by inverse flattening. It can mix the coordinates of native extension-field elements and, depending on packing boundaries, coordinates from different native elements. One must not replace this induced action with an asserted `L`-linear scalar fold.

### Why retaining only the scalar evaluation fails

In `R_F=F_q[X]/(X^N+1)`, take `rho=X` and `y=X^(N-1)`. Then

`ct(y)=0`, but `ct(rho*y)=-1`.

Thus `ct(rho*y)` cannot be computed as `rho*ct(y)`. SuperNeo avoids this problem by retaining and folding the complete `y in R_A`, and applying `ct` only where its scalar meaning is needed. Theorem 11 is not a theorem that scalar evaluations alone support nonconstant ring folding.

## 6. Constraint multiplication and the ProtogaLattice boundary

Coefficient packing does not turn field coordinatewise multiplication into ring multiplication. For a base vector with a single one in coefficient position 1, `v=(0,1,0,...)`, one has

`Pack_F(v)=X`,

`Pack_F(v coordinatewise_product v)=X`,

but `Pack_F(v)*Pack_F(v)=X^2`.

These are different for ProtogaLattice's `N=64`. Likewise, `ct(ab)` generally differs from `ct(a)ct(b)`; the example `a=X`, `b=X^(N-1)` gives `-1` versus zero.

For a field-native R1CS row with linear forms `l(z),r(z),o(z)`, SuperNeo gives ring linear forms `L_hat(W),R_hat(W),O_hat(W)` such that

`ct(L_hat(W))=l(z)`, `ct(R_hat(W))=r(z)`, `ct(O_hat(W))=o(z)`.

The desired equation is therefore

`ct(L_hat(W))*ct(R_hat(W))-ct(O_hat(W))=0`.

It is **not**, in general, either of the following stronger/different equations:

`L_hat(W)*R_hat(W)-O_hat(W)=0 in R_q`,

`ct(L_hat(W)*R_hat(W)-O_hat(W))=0`.

The constant-term operations cannot simply be hidden inside a claim that the resulting map is an ordinary low-degree polynomial in the packed ring variables. ProtogaLattice's Theorem 1 and quotient protocol require such a polynomial map over `R_q`. SuperNeo instead authenticates matrix evaluations and checks the nonlinear CCS expression in its field sumcheck, then folds the resulting linear ring-evaluation relations. These are compatible building blocks, but not the same relation invariant.

This distinction does not establish an impossibility of combining the schemes. It identifies exactly what a combined design must supply: a proved reduction from field constraint satisfaction to a relation that the chosen ProtogaLattice backbone actually supports, or a separately analysed enlargement of that backbone to include the necessary coefficient maps. Merely substituting `Pack` in the witness constructor is insufficient.

## 7. Implications for the proposed implementation

The encoding module can be specified immediately:

1. Pin `F`, native field `L`, challenge field `K`, compatible embeddings into `A`, and the ordered basis of `L/F`.
2. Implement `Flat`, `Unflat`, blockwise `Pack`, and `Unpack` with exact lengths and explicit padding.
3. Keep centered-lift norm checks on the flattened base coordinates. For a fixed integer witness, packing is simply a rearrangement of coefficients.
4. For `X^64+1`, implement the signed-reversal row transform and prove/test the constant-term matrix-product identity against direct field arithmetic.
5. Represent full evaluation claims in `R_A`, never only their constant terms, when they will be folded with ring challenges.
6. Bind the native relation descriptor, basis, transform convention, block ordering, and public-input layout into the protocol identity.
7. Leave the nonlinear field-relation adapter as a separate protocol component until its acceptance predicate and composition are established.

These changes do not by themselves repair the earlier parameter findings. In particular, norm-preserving packing does not increase ProtogaLattice's small-challenge entropy, improve its rerandomization degree, define its missing sampler, or establish the security of an extension-field range proof. If the combined relation adds witnesses, commitments, auxiliary accumulators, or changes the ring, the corresponding dimensions and adversarial norm bounds must be estimated again.

## 8. Source map and limits of this analysis

| Topic | Exact source location |
|---|---|
| Base/native/challenge/ambient fields and general cyclotomic rings | Definition 1, p. 18 |
| Compatible padding dimensions | Remark 1, p. 19 |
| Coefficient maps and coefficient norm | Definitions 2-3, p. 19 |
| Coefficient embedding | Definition 13, pp. 22-23 |
| Flattening, packing, bijection, shared base-ring witness | Definition 14 and Remark 2, p. 23 |
| Norm-preserving interpretation | Technical overview, p. 10; Definitions 3 and 14 |
| Constant-term Gram matrix and invertibility | Lemma 5, p. 23; Corollary 1, p. 24 |
| Basis-expanded public transform | Definition 15 and Remark 3, p. 24 |
| Block/vector/matrix inner-product identities | Lemma 6 and Theorems 8-9, pp. 24-25 |
| Coefficientwise matrix-evaluation identity | Theorem 10, p. 25 |
| Homomorphism under arbitrary ring challenges | Theorem 11, p. 26 |
| Norm and relation evaluations using the same packed witness | Remark 4, pp. 26-27 |

The source establishes the embedding and evaluation identities. The applicability conclusions above are mathematical deductions from those identities and the previously reviewed ProtogaLattice v4 interface. This is not a fresh audit of the full SuperNeo protocol or its security parameters, and it does not claim a completed combined construction.
