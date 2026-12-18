# ProtogaLattice v4: implementation test plan

This plan describes acceptance tests for a future implementation of [the specification](specification.md). It is not a claim that the protocol implementation exists or that these tests have passed. Exact algebra checks executed during this review are in the separate [review artifacts](../review/).

## Test environments and fixtures

Use deterministic toy profiles with actual cyclotomic quotient rings, including reducible quotients with zero divisors. Record prime, polynomial, matrix seed or explicit matrix, challenge sequence, relation descriptor and transcript bytes with every fixture. Maintain an independent arbitrary-precision reference implementation. A scalar-field mock is useful for debugging but cannot replace ring tests. Use small dimensions for exhaustive searches and representative 70/74-bit moduli for arithmetic boundaries.

### A. Arithmetic and parameter validation

| Test | Required outcome |
|---|---|
| Direct negacyclic multiplication of basis monomials, maximal residues, negatives, zero and random vectors | Exact agreement with integer convolution modulo `X^N+1` and `q` |
| Fixed-limb multiplication at 70/74-bit limits | Agreement with arbitrary precision; no truncation of 140/148-bit products |
| Partial transform round trip and multiplication, when implemented | Agreement with the coefficient reference, fixed CRT factor/root order |
| Full scalar NTT attempted for an incompatible prime | Explicit unsupported-domain error |
| Norm computation before/after modular reduction | Integer bounds remain distinct from centered-residue norms |
| Every pair of distinct toy challenge elements | Difference is a unit; exhaustive cardinality and operator norm agree with manifest |
| Deliberately nonunit difference in a reducible quotient | Profile validation rejects it |
| Incorrect cardinality, coefficient cap, bound or certificate digest | Profile validation rejects it |
| Missing exact modulus or sampler, or a missing extension polynomial when the extension profile is requested | Profile cannot obtain a validated type |
| Declared 128-bit target with paper `T=48` cardinality ceiling and `t=21/24` | Error-budget validation rejects the claimed certificate |
| Bound generator near integer-root and horizon boundaries | Exact inequalities and all four MSIS terms recomputed without floating-point rounding |

### B. Commitments, layouts and codecs

1. Compare explicit-matrix and streamed-key multiplication; verify that the first `m` extended columns are exactly `A`.
2. Test MLE indexing on a single nonzero coefficient at each corner and at a non-Boolean point. Check the coefficient/ring evaluation identity in Lemma 5.
3. Round-trip canonical residues and polynomial arrays; reject `q`, unused high bits, extra bytes, short arrays, oversized lengths, duplicate fields and invalid polynomial degree.
4. Fuzz parsers with hard allocation limits. A parsed proof never controls an unchecked vector size or an unbounded allocation.
5. Check every signed witness boundary and malformed negative encoding. Noncanonical modular residues cannot bypass integer norm checks.

### C. Fold algebra and malicious cases

1. For `k=1,2,3` and degrees `d=2,5`, evaluate exact identities at all suffix-one interpolation points. Check all nonzero terms, including `K_0j` and `c_0=y_0`.
2. Verify that every monomial reduces to its prescribed remainder under the correctly oriented ideal, and that changing generator order only changes quotient representatives within the identity.
3. Feed valid incoming and fresh witnesses, compute `F`, quotients and the complete fold, then independently check the output relation and norm.
4. Feed an invalid fresh witness, invalid old accumulator, altered `F_0`, corrupted quotient, omitted quotient, wrong degree, or modified commitment. The composed protocol and terminal decider must reject except for the actual toy protocol's quantified challenge error; do not demand zero error for a probabilistic algebraic check.
5. Replace the binary-power delta sequence by the older consecutive-power sequence in a negative fixture and reproduce a collision that the correct implementation avoids.
6. Mutate the implementation to set `c_0=1` and verify that the existing relation tests detect the change. This is a regression test, not the current protocol.

### D. Boot decomposition and algebra

1. Exhaustively decompose coefficients in small intervals, including `0`, `±1`, `±(b-1)`, `±b` and `±gamma'`. Check exact recomposition, digit bounds and fixed digit count.
2. Check `L_j(D)=b^j` and the zero ghost witness with `f(0)=0`.
3. Check both reconstruction equations independently. Corrupt each digit commitment, error term, quotient, sign and public base in turn.
4. Verify the output relation and norm at every toy challenge; reject attempts to reuse a transcript with different intermediate state or beta.
5. If the optimized codec omits `T_0,E_0`, compare its reconstructed mathematical message and transcript with the full codec; the protocol/encoding identifiers remain explicit.

### E. Range proof

1. Exhaustively verify exact-sum gadget coverage for small bounds, including ternary-bound transitions. Demonstrate why plain powers of three need not enforce the requested exact interval.
2. Verify both witness decompositions and the packed layout, unused zero blocks and commitment-prefix consistency.
3. Corrupt one ternary coefficient to `2`, one recomposition digit, each main witness norm boundary, or the padded block of a relaxed opening. Check rejection by the appropriate polynomial/commitment/terminal check.
4. Mutate each sumcheck round's degree and endpoint sum; swap rounds or remove the last round. Reject before using the next challenge.
5. Corrupt each terminal ring evaluation, coefficient evaluation, `v_rp`, `chi` coefficient, `U_0`, `V_1`, or line-polynomial endpoint. Check that the corresponding final relation fails or the verifier rejects immediately.
6. Check the precise Figure 5 statement uses incoming `w_0` and intermediate `w_mid`, not the post-Boot `w_next`.
7. Test zero and repeated line points; these are legitimate sampled values unless the proven profile explicitly excludes them. Do not add rejection rules simply to avoid implementation edge cases.
8. Extension-field profiles remain rejected until their representation, terminal relation, sampler and proof obligations are complete. A mock extension sampler is not a passing extension-profile test.

### F. Transcript and composition

Record the entire sequence of labels, absorbed bytes, rejection-counter expansions and challenges for prover and verifier. Compare traces byte-for-byte. Changing any bound statement, key, relation, input order, cycle counter, point, parameter or prior state must change the transcript at or before the affected challenge.

Run zero cycles, one cycle and several cycles. Check initialization, correct counter updates, input/state ordering, final main and side openings and failure transactionality. Test a valid main accumulator with an invalid side accumulator and the reverse. Neither may be accepted. Test invalid intermediate statements and altered previous-state digests. Reject cycle `D+1` without silently refreshing, resetting a side state or reusing a smaller norm bound.

Verify the backward extraction bound schedule independently with exact arithmetic: terminal `D*Delta`, boundary `j` bound `(2D-j)*Delta`, and the corresponding Corollary 2 MSIS terms. This arithmetic check validates accounting only; it is not an implemented extractor or a composition proof.

### G. Application and final-proof boundaries

The base API must reject a request for arbitrary R1CS public-input semantics, IVC, zero knowledge, an unbounded cycle count or succinct compression when no adapter/backend is supplied. Once supplied, test malicious assignments changing public inputs, the constant wire, initial state, program/key identity, intermediate state and final state. A witness generator's host assertion cannot serve as one of these constraints.

A final argument backend must prove both terminal commitment equations, both norm bounds, the nonlinear main relation and the side MLE relation. Remove each check in mutation tests and confirm that the adversarial fixture catches the omission. An accepted mock prover trace is insufficient; use independent proof verification for the selected backend.

### H. Engineering and measurement

Before optimization, save reference vectors and hashes. For each optimized kernel, run differential tests across boundaries and random inputs; include sanitizers where native code is used. Inspect constant-time properties separately from functionality. Measure memory and I/O using actual completed protocol runs, including the terminal checks. Report test failures and unsupported profiles rather than replacing failed estimates or proofs with placeholders.

Release criteria for a research prototype are a complete toy profile, all phase and terminal checks, public-data verification of serialized transcripts, reproducible fixtures, precise unsupported-feature behavior, and accurate property labels. A security-reviewed release additionally requires a complete concrete profile and the outstanding mathematical obligations from the construction and parameter reviews.
