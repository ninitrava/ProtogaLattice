# Can SuperNeo's encoding be used in ProtogaLattice?

**Assessment, 16 December 2026.** Yes, as a witness representation and as an interface for ring-linear evaluation claims. It preserves coefficient norms and fits the ring used in the supplied ProtogaLattice manuscript. It does **not**, by itself, compile arbitrary field constraints into ProtogaLattice's ring-polynomial relation. An additional reduction of knowledge, or a more expensive relation compiler, is required.

This assessment uses the requested `lattice_crypto_engineer` specialists and the lattice-proof-engineering procedure. It concerns the supplied 35-page [ProtogaLattice v4](../review-protogalattice-v4-20261215/source/README.md), SHA-256 `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`, especially Definition 5 and the field-native-relations discussion on p. 9. That discussion already anticipates a SuperNeo/Cyclo-style reduction and leaves its benefit open. The analysis below makes the interface and its limitations explicit.

SuperNeo references are to the 60-page [author-hosted paper](https://www.microsoft.com/en-us/research/wp-content/uploads/2026/10/Neo-and-SuperNeo.pdf), linked by [Microsoft Research](https://www.microsoft.com/en-us/research/publication/neo-and-superneo-post-quantum-folding-with-pay-per-bit-costs-over-small-fields/) when checked on 16 December 2026. The downloaded version is pinned in [provenance.json](source/provenance.json); direct ePrint access was unavailable. Cyclo references are to the pinned [40-page version](https://opencryptology.org/2026/359.pdf), ePrint 2026/359, §2.6. Source statements and the proposed adapters below are distinguished explicitly.

## 1. The representation transfers directly

Write

$$
 R_q=\mathbb F_q[X]/(X^N+1),\qquad
 z\in\mathbb F_q^{Nm}.
$$

SuperNeo's base-field packing is

$$
 W_j=\operatorname{Pack}(z)_j
   =\sum_{a=0}^{N-1}z_{jN+a}X^a,
 \qquad 0\le j<m.
$$

This is an $\mathbb F_q$-linear bijection. Its inverse reads the canonical degree-$<N$ representatives coefficient by coefficient. With centered coefficient norms,

$$
 \|W\|_\infty=\|z\|_\infty.
$$

For ProtogaLattice's $N=64$, this packs 64 base-field witness coordinates into each ring element. It needs neither a fully split ring nor an NTT. In particular, the partial splitting of the paper's ring is no obstruction to this encoding. These are Definition 14 and its immediate norm consequence in SuperNeo; no new cryptographic assumption is needed for the representation identity.

For a native relation field $L=\mathbb F_{q^\tau}$, first expand each entry in a fixed ordered $\mathbb F_q$-basis. Packing then uses $\tau n/N$ ring elements for $n$ native entries, after explicit padding. The norm is the norm of these base-field coordinates. The construction does not embed a field of a different characteristic into $\mathbb F_q$; that case requires non-native arithmetic and its own constraints.

**Smallness remains a requirement.** Packing an arbitrary $\mathbb F_q$ element does not make it small. ProtogaLattice's fresh bound $B=1$ applies only to ternary coefficients, or to a constrained digit encoding that produces such coefficients. If a length-$n$ witness is first represented by $\ell$ binary digits per coordinate, its packed width is approximately $\lceil n\ell/N\rceil$, and the computation must be proved about the reconstructed values. It is not $\lceil n/N\rceil$ with bound one for free.

## 2. What is compatible with folding

For a public row block $a=(a_0,\ldots,a_{N-1})$, define

$$
 a^\vee(X)=a_0-\sum_{i=1}^{N-1}a_iX^{N-i}.
$$

For $w(X)=\sum_i z_iX^i$,

$$
 \operatorname{ct}(a^\vee w)=\sum_i a_i z_i.
$$

Apply this signed reversal to every block of every matrix row, obtaining $\widehat M$. Then

$$
 \operatorname{ct}(\widehat M\operatorname{Pack}(z))=Mz.
$$

The public matrix is transformed; the witness coefficients are unchanged. This specializes SuperNeo's Theorems 8–9 to the negacyclic ring. For extension-field native relations, the public row transform additionally incorporates the chosen field basis, as detailed in [source-analysis.md](superneo/source-analysis.md).

At a fixed row-evaluation point $r$, retain the **complete ring-valued evaluation**

$$
 Y(W)=\operatorname{MLE}(\widehat M W,r).
$$

If the challenge field is $K/\mathbb F_q$, computations take place in the appropriate coefficient extension $R_E=E[X]/(X^N+1)$, where $E$ contains both the native and challenge fields. For arbitrary ring challenges $c_i\in R_q$,

$$
 Y\!\left(\sum_i c_i W_i\right)=\sum_i c_iY(W_i),
 \qquad
 A\!\left(\sum_i c_i W_i\right)=\sum_i c_i AW_i.
$$

Thus SuperNeo's **full** evaluation homomorphism supports ProtogaLattice's nonconstant ring challenges. It is not limited to challenges in the base field. This is precisely the content of SuperNeo's Theorem 11 for common matrices and common evaluation points.

The decoded folded vector is
$\operatorname{Unpack}(\sum_i c_i W_i)$. Ring multiplication acts on its coefficient blocks by negacyclic convolution; it is not an ordinary scalar fold of the original field coordinates.

## 3. Why packing alone does not compile field constraints

ProtogaLattice requires an ordinary polynomial map
$f:R_q^m\to R_q^s$, with $f(0)=0$, and folds its polynomial identities. Field coordinatewise multiplication is not ring multiplication after coefficient packing.

For example, the field vector $z=(0,1,0,\ldots,0)$ satisfies every coordinatewise Boolean constraint $z_i^2=z_i$. Its packed representation is $W=X$, but

$$
 W^2-W=X^2-X\ne0 \quad(N=64).
$$

Similarly, for a field R1CS row with linear forms $l,r,o$, the desired condition is

$$
 \operatorname{ct}(\widehat l W)
 \operatorname{ct}(\widehat r W)
 -\operatorname{ct}(\widehat o W)=0.
$$

It cannot simply be replaced by
$(\widehat l W)(\widehat r W)-\widehat o W=0$, or by the constant term of that product. For instance,

$$
 \operatorname{ct}(X)=\operatorname{ct}(X^{N-1})=0,
 \qquad \operatorname{ct}(X\cdot X^{N-1})=-1.
$$

The same example shows why scalar evaluation claims alone cannot be folded: with $c=X$ and $Y=X^{N-1}$, $\operatorname{ct}(cY)=-1$ whereas $c\operatorname{ct}(Y)=0$. SuperNeo avoids this loss by retaining all coefficients of $Y$.

These are counterexamples to the naive substitutions, not an impossibility result for combining the protocols.

## 4. Two possible adapters

| Route | Preserves packed witness width? | Preserves direct polynomial folding? | Status |
|---|---:|---:|---|
| Use packing for an already ring-native relation | Yes | Yes | Direct representation change, subject to the existing bounds |
| Field sumcheck followed by full ring-evaluation claims | Yes, before auxiliary transcript costs | Nonlinear field constraints are discharged by an added protocol | Source-supported building blocks; PGL composition still required |
| Authenticate all Galois conjugates and compile coefficient maps | No: $N$-fold witness expansion | Yes, algebraically | Derived construction with explicit proof obligations |

### A. Sumcheck and ring-evaluation claims

The natural adapter follows SuperNeo's CCS reduction and the pattern explained in Cyclo §2.6:

1. Commit to the packed, bounded witness before sampling challenges.
2. Run the field or extension-field sumcheck for the native polynomial constraints.
3. Supply full ring-valued matrix evaluations. Apply the constant-term map only to the scalar values used in the sumcheck terminal predicate.
4. Prove or accumulate the resulting ring-linear evaluation claims, together with the original commitment, range bound, and public-input binding.

Cyclo uses a digit-polynomial decoding map rather than exactly SuperNeo's coefficient packing, so its theorem should not be cited as if it already instantiated this combined protocol. Its relevant contribution here is the reduction pattern: the nonlinear relation stays over the field, and the terminal witness claims are linear over an extended ring.

There is an additional PGL-specific interface issue. An equation $L(r)W=Y$ depends on the transcript challenge $r$, whereas Definition 5 folds a fixed map $f$ and fixed commitment key. One cannot silently fold instances for different maps $f_r$. Appending $L(r)$ to a commitment matrix works for a single common query, but does not solve changing queries in later cycles. A complete design needs a linear-evaluation accumulator with a relinearization protocol, or a fixed relation for committed protocol transcripts of the kind mentioned on PGL p. 9. Its transcript scalars, public inputs, and range bounds must also be represented and bound explicitly.

This route is promising when the application is already field-native or already pays for sumcheck. It introduces sumcheck into a system whose folding backbone avoids it. No net prover, verifier, or proof-size improvement follows from packing alone.

### B. A direct, larger polynomial relation

There is also an algebraic construction that preserves a polynomial relation without treating constant-term projection as ring-linear. This is a derived candidate, not a result claimed by either paper.

Let $G=(\mathbb Z/2N\mathbb Z)^\times$, $\sigma_a(X)=X^a$, and include
$U_{a,j}=\sigma_a(W_j)$ for all $a\in G$. Since $N$ is a power of two, $|G|=N$. For odd $q$, define the ring-linear forms

$$
 D_{j,r}(U)=N^{-1}\sum_{a\in G}\sigma_a(X^{-r})U_{a,j}.
$$

On a genuine orbit, these equal the original field coefficients as constant ring elements:

$$
 D_{j,r}(U)=z_{jN+r}.
$$

This is the cyclotomic trace identity. Substituting these linear forms into a field polynomial relation $P$ gives an ordinary ring polynomial $\widehat f(U)=P(D(U))$, of the same degree. If required, homogenize $P$ and bind the homogenizing coordinate to one. The detailed construction, including packing output equations, is in [integration.md](integration/integration.md).

The orbit condition must be authenticated. Use blocks $\sigma_a(A)$ and fresh targets $\sigma_a(t)$. Tight short openings to these targets force the extracted blocks to be conjugates, unless they give a short collision for the original Ajtai key. This has a direct binding reduction: a nonzero kernel block $v_a$ for $\sigma_a(A)$ maps to $\sigma_a^{-1}(v_a)$ in the kernel of $A$, with unchanged coefficient norm. The derived block key is correlated and must not be modelled as a new uniformly random dense MSIS matrix.

A subtle point is that ordinary PGL folding leaves the orbit subspace:
$\sigma_a(cW)=\sigma_a(c)\sigma_a(W)$, generally not $c\sigma_a(W)$. The proposed invariant therefore permits arbitrary enlarged accumulator witnesses $U$; only fresh inputs have conjugate commitment targets. The native polynomial $\widehat f$ is defined on the entire enlarged module. Establishing orbit consistency at extracted fresh inputs requires the tight range-proof output, not merely PGL's relaxed opening. This distinction must survive bootstrapping and the final reduction.

Public coefficient values can be bound by appending the fixed linear rows $D_{j,r}$ to the derived key with the corresponding public values as targets. Such rows inherit binding from the Ajtai blocks. They also allow a homogenizing coordinate to be fixed to one on fresh inputs without violating $\widehat f(0)=0$. The accumulated normalization targets subsequently evolve with folding and bootstrapping; they are not required to remain one.

For $N=64$, this route expands $m$ packed ring witness elements to $64m$. Its basic commitment state has $64\kappa$ ring coordinates before public-input rows, although fresh conjugate targets can be derived from one commitment. Accumulated targets are generally independent blocks. This largely removes the witness-storage benefit of coefficient packing and is mainly useful as an existence construction or reference compiler. The algebra and collision reduction do not establish the full folding/range-proof composition.

## 5. Implementation boundary and parameter consequences

The representation layer can be implemented independently of the unresolved adapter:

| Module | Contract |
|---|---|
| `FieldLayout` | Pin characteristic, native/challenge extensions, bases, compatible embeddings, padding, and public-coordinate layout |
| `Pack` / `Unpack` | Inverse maps on exact declared lengths; centered coefficient norm equality |
| `TransformRow` | Signed reversal for $X^N+1$; basis expansion for native extension fields |
| `RingEvaluationClaim` | Bind matrix identity and query point; carry all coefficients in $R_E$ |
| `FieldRelationAdapter` | Separate protocol with explicit challenge order, public-input checks, and extraction statement |
| `PGLAdapter` | Fix the relation across folded instances; specify the accumulator and refresh invariant |

For unchanged $q,N,A,m$ and identical coefficient bounds, packing merely reinterprets the same MSIS instance; it does not change a lattice-estimator input. For changed width, digit bounds, auxiliary witnesses, ring degree, or modulus, the binding assumptions and attack estimates must be derived again. The orbit route additionally requires the structured-key reduction described above. Existing estimates are not a security certificate for either combined protocol. In particular, switching to SuperNeo's smaller base field is a parameter redesign, not an encoding optimization.

The ring challenge distribution, unit-difference conditions, relaxed extraction bounds, range-proof composition, and Fiat–Shamir statement remain those of the selected combined construction. None is supplied by the encoding identity.

## 6. Evidence and recommendation

The exact identities were checked against SuperNeo Definitions 13–15 and Theorems 8–11, and Cyclo's reduction was checked against its §2.6 terminal equations. Relevant PDF pages were rendered for formula verification. [Executable algebra checks](integration/check_integration.py) and [their output](integration/algebra-results.json) cover packing, transformed inner products, full ring-linear evaluation folding, the failed naive substitutions, the proposed trace lift, and the derived-key kernel conversion. All 250 deterministic cases over $\mathbb F_{17}[X]/(X^4+1)$ and 20 over $\mathbb F_{97}[X]/(X^{64}+1)$ passed. The second modulus matches the paper's partial-splitting congruence, but both are deliberately insecure test moduli. These are algebraic checks, not a security proof or a performance benchmark.

**Recommendation:** adopt SuperNeo coefficient packing as the witness representation when the flattened witness coordinates are suitably bounded. Keep field-relation support as a separate protocol component. For an efficient field-native implementation, investigate the sumcheck/evaluation adapter first and specify how its changing claims enter a fixed PGL relation. If avoiding sumcheck is essential, the conjugate-witness construction gives a concrete algebraic fallback, but its $64$-fold expansion makes it an unattractive default for the current ring.

Companion notes: [exact SuperNeo source analysis](superneo/source-analysis.md); [integration derivation and proof obligations](integration/integration.md). No manuscript text or earlier parameter results were modified.
