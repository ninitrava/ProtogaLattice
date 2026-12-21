# Parameters and provenance

The construction follows the supplied 35-page `ProtogaLattice_v4 (1).pdf`,
Figure 2 (page 17), Definition 5, Lemma 2, Theorems 2–3, Section 6.1 (pages
20–21), and Appendix C.1–C.2, including Figure 5 (page 28).
PDF SHA-256:
`4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`.

Starting code: `/Users/anca/IOG_Github/ProtogaLattice`, commit
`3a103a1465986499cd8a0036871c34f81b1bd634`. The supplied specialist profile was
`/Users/anca/Documents/ChatGPT/PGL/.codex/agents/lattice_crypto_engineer.toml`.
Earlier manuscript variants and repository research notes are not construction
sources for this implementation. The user subsequently specified separate
bounded-ball and CRT-field challenge domains; that instruction is recorded in
the implementation contract. No paper file was edited.

`pgl_core::paper_params::PAPER_PROFILES` contains all twelve Table 3 rows:
degree 2/5, `mN=2^27/2^30`, and `k=1/2/3`. Each profile records the stated rank,
communication sizes and depth. Those entries are paper claims, separate from
measured timings, reference encodings and security certification.

Common parameters are `N=64`, `B=1`, `T=48`, `k'=2`, `b=6912`, and
`gamma=995184`. Applying the printed honest norm recurrences gives:

| k | gamma_prime |
|---:|---:|
| 1 | 47,768,881 |
| 2 | 47,768,977 |
| 3 | 47,769,073 |

The full profiles have `m=n=2^21` or `2^24`. Smaller circuit tests must explicitly
report their actual `m,n`; changing those dimensions does not measure a full
paper workload.

The [Figure 5 implementation](figure5.md) derives 14 incoming and 17 folded
limbs for every profile. Padding to 32 blocks gives 32 or 35 sumcheck rounds
at the nominal dimensions. The range proof uses the base-field challenges
specified in Appendix C.2. The Table 2 extension degree `u=2` remains metadata.

## Exact modulus choices

The paper specifies bit lengths, not exact primes. With the user's permission,
this implementation selects:

| Name | q | Factorization of q-1 |
|---|---:|---|
| Q70 | 1,167,984,008,789,062,500,001 | `2^5 * 3^7 * 5^22 * 7` |
| Q74 | 18,845,094,946,289,062,500,001 | `2^5 * 3^8 * 5^17 * 7^6` |

Both satisfy `q=33 mod 64`. Here `d'=16` is the number of irreducible factors of
`X^64+1`; each factor has degree `64/16=4`. It is not the extension degree.

Complete Lucas primality certificates are stored beside the constants and
verified by the arithmetic backend. An independent bit-serial modular-arithmetic
test rechecks the full factorization, Fermat conditions and gcd witnesses. The
backend accepts these two certified primes and trial-verified small primes below
`2^31`; arbitrary unsupported large moduli are rejected.

Scalar multiplication uses base-`2^32` Horner reduction when the direct product
does not fit `u128`. For canonical inputs with `q<2^80`, every intermediate is
below `2^113`. No 148-bit product is truncated. Ring multiplication is direct
negacyclic convolution; the factorization is used for the challenge embedding,
not an optimized multiplication backend.

No new lattice-estimator run or claim of 128-bit security accompanies these
primes. Challenge-set invertibility, extraction bounds, soundness composition,
and the paper's claimed security target remain distinct from arithmetic
correctness and matching its tabulated parameters.

