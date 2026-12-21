# Challenge domains and sampling

## Figure 2

This is the user's explicit refinement of the Figure 2 challenge domains. All
twelve profiles use `N=64`, `d'=16`, `c_max=3`, and `T=48`:

- Each `y_j` is uniform in
  `C = {c in Z[X]/(X^64+1): ||c||_infinity <= 3, ||c||_1 <= 48}`.
- `delta` and `alpha` are independent uniform elements of the unital diagonal
  copy of `F_(q^4)` in `Rq`. They do not multiply integer witnesses.
- Draws are independent. Live execution uses buffered `/dev/urandom` reads.
  Fixed seeds and scripted tapes are confined to regression tests.

## Figure 5

[`RangeTranscript`](../crates/pgl-range/src/transcript.rs) uses the same ball
for the independent challenges χ_d, χ′, χ₀, …, χ_k in the cycle variant.
The standalone proof uses a separate transcript domain and omits χ′, leaving
k + 2 short challenges. The transcript samples each coordinate
of τ and the sumcheck point, the batching scalar ρ and the final line challenge
α uniformly in ℤq by masked-bit rejection. In particular, Figure 5's α and
Figure 2's α have distinct domains and transcript labels. The
[protocol notes](figure5.md) give the full message order and explain the
difference from the extension-field estimate in Table 2.

## Uniform bounded-ball sampling

The exact cardinality is
`32256553525754840552958491706176053147137` (approximately `2^134.5667`).
Counts require more than 128 bits. The implementation uses three 64-bit limbs;
`7^64 < 2^180` bounds all supported counts.

Let `D(n,b)` count length-`n` coefficient vectors with the stated coefficient
bound and l1 norm at most `b`. The recurrence is

```text
D(0,b) = 1
D(n,b) = D(n-1,b) + 2 * sum_(a=1)^min(3,b) D(n-1,b-a).
```

A rank is drawn uniformly below `D(64,48)` by masked-bit rejection. Unranking
partitions the rank interval into blocks for coefficients `0,-1,+1,-2,+2,-3,+3`,
using the exact remaining counts. Consequently every vector in the entire ball
has the same probability; the implementation does not restrict to the shell or
to a fixed Hamming weight. Rejection occurs only when an unbiased integer draw
is outside its sampling interval, before any challenge is emitted. It does not
retry proofs or condition on an acceptance predicate.

Regression tests compare exact large counts, exhaustively enumerate small balls,
check unranking above `2^128`, and test rejection/masking and entropy failures.

## Reproducible diagonal CRT embedding

For each pinned prime, choose the smallest integer `g>=2` such that
`omega=g^((q-1)/32)` has order 32. The result is `g=11` for both primes:

| Prime | omega |
|---|---:|
| Q70 | 475098364382142332676 |
| Q74 | 13031999781030309813689 |

Set `r_i=omega^(2i+1)` in increasing index order, for `0<=i<16`. Then
`X^64+1 = product_i (X^4-r_i)`. Fix the field
`F=F_q[z]/(z^4-omega)` and identify component `i` with `F` by
`X -> z^(2i+1)`. Let `a_i` be the inverse of `2i+1` modulo 128. Define

```text
E_i = (1/16) * sum_(j=0)^15 r_i^(-j) X^(4j)
h_i = r_i^floor(a_i/4) X^(a_i mod 4)
h   = sum_i E_i h_i
embed(a0,a1,a2,a3) = a0 + a1*h + a2*h^2 + a3*h^3.
```

The idempotents are orthogonal and sum to one. In every component, `h` maps to
`z`, and `h^4=omega`. Projection to component zero is a left inverse of `embed`,
which gives injectivity. This is a unital field embedding into the product;
embedding into only one factor would instead create zero divisors.

Four independent canonical `F_q` coefficients are sampled by masked-bit
rejection and embedded. `CrtField` supports membership-checked decoding,
multiplication and polynomial-Euclidean inversion. Tests check all component
residues, idempotents, field identities and inverses at both primes.

## Interactive transcript boundary

`InteractiveTranscript` is an in-process verifier challenge source. It enforces
the schedule `context -> delta -> F -> alpha -> K -> y_0,...,y_(k-1)` and draws
each challenge only when that phase is reached. The public context binds the
sampling domain, modulus, embedding generator and ball cardinality.

The benchmark verifier replays the actual recorded random challenges against the
proof and public input, then compares the full transcript. It receives no
witness. Replay does not make the protocol noninteractive: this implementation
does not implement Fiat-Shamir or a cryptographic transcript hash. A custom
`Transcript` is trusted to supply challenges from its declared field; the live
provider enforces the specified distribution. Core checks additionally reject
noncanonical ring values and short challenges outside either norm bound.

## Scope of the strong-sampling-set justification

For the coefficient infinity norm, negacyclic multiplication by `c` has operator
norm `||c||_1`. Thus the chosen ball realizes the honest bound `T=48` exactly.
For differences of two challenges, the worst-case coefficient and Euclidean
norm bounds are 6 and 24.

At Q74, the paper's Lemma 2 certifies invertibility because
`Q74 > 24^16`, equivalently `6 < Q74^(1/16)/sqrt(16)`. At Q70 this sufficient
condition fails, as does the lemma's Euclidean sufficient condition. This does
not establish a nonunit difference. The user explicitly retained `d'=16` for
both modulus sizes after this gap was identified; the implementation records
the gap and does not claim that the 70-bit ball has been certified strong.

Field challenges have invertible nonzero differences by the unital field
embedding. This fact, sampler correctness, and honest folding equations do not
constitute a new soundness/composition proof for the modified challenge domains.
The implementation makes no independent 128-bit security claim.

