# Batched range proof PGL-RP

The [pgl-range crate](../crates/pgl-range/src/lib.rs) implements Appendix C.1–C.2
and Figure 5 of ProtogaLattice v4. The standalone proof checks the range
of the incoming witness $w_0$ and the ternarity of $k$ fresh witnesses.
The cycle proof also checks the intermediate folded witness $w'$.
The accumulator relations and the correctness of the fold remain separate
obligations.

## Standalone Fold inputs

Appendix C recovers Definition 7 by omitting $w'$ from Figure 5.
The [single-step example](../crates/pgl-range/examples/fold_input_overhead.rs)
uses `Layout::for_fold_inputs`, `initial_fold_input_side` and
`RangeTranscript::for_fold_inputs`. Pass `BatchInputs` and `BatchWitnesses`
with `folded: None` to the prover. Pass the same public batch to the verifier.
The verifier enforces the presence or absence of both folded evaluations
from the statement. These two message fields now have type `Option<Ring>`.

In the formulas below, omit the folded limbs, the reconstruction term
weighted by ρ^(k+2), both evaluations of $w'$, and the χ′ term. The resulting
side update has growth bound Δ = T (1 + γ + k), computed by
`fold_input_delta`. Use `validate_fold_input_opening` with the corresponding
key and bound. Keep this side state separate from the cycle variant.
At m = 1,024 and N = 64, the 14 incoming limbs occupy 16 padded blocks
and require 20 sumcheck rounds for both [k = 1](../benchmarks/fold-inputs/README.md)
and [k = 3](../benchmarks/fold-inputs/k3/README.md).

## Running Fold and the cycle range proof

```sh
cargo run --release -p pgl-range --example figure5 -- --profile 2 --width 4
cargo test -p pgl-range
```

The [example](../crates/pgl-range/examples/figure5.rs) runs Figure 2 and
then Figure 5 on the same batch. R1CS profiles 0–5 retain the selected
modulus, ring degree, arity and rank. The example uses a power-of-two width
of at least two and limits the raw extension key to 512 MiB. Its printed
`target_m` and `m` distinguish the nominal and executed widths. It skips
Figure 3 and therefore does not implement a complete fold-and-bootstrap cycle.

1. Derive `Layout::new(params)`. Use a fixed extension key A-hat of rank κ
   and width `extended_width`. Check `extended_key.ensure_prefix(&fold_key)?`
   against the width-m key used in Figure 2. Figure 5 takes only A-hat and
   interprets its first m columns as A.
2. Build `RangeInputs` from the incoming main state, **Figure 2's output**
   and the ordered fresh commitments. Provide their integer openings in
   `RangeWitnesses`. The two main states include β and e for transcript
   binding. The range verifier does not evaluate the underlying relation.
3. Start with `initial_side(params)?` and a zero witness of width
   `extended_width`. For subsequent invocations, carry the previous public
   side claim and its opening. The application tracks depth.
4. Call `prove(params, extended_key, inputs, side, witnesses, transcript)` to
   obtain `(proof, next_side, next_opening)`. The public call
   `verify(params, extended_key, inputs, side, proof, transcript)` returns
   the next side claim. The verifier supplies the challenges. For a local
   replay, use `RangeTranscript::replay` and compare the entire event log
   as in the example. A prover-supplied tape cannot serve as verifier randomness.
5. Given the actual opening, `validate_side_opening` checks the commitment,
   evaluation and coefficient bound in Definition 12. It is a witness check.
   Public verification alone leaves a pending claim.

## Decomposition and layout

For bound B, [layout.rs](../crates/pgl-range/src/layout.rs) starts with
S = 0 and appends the weight min(2S + 1, B − S) until the weights sum to
B, updating S after each step. The three translates of the previous
interval by the signed weight cover every integer in the enlarged interval.
This gives exactly ⌈log₃(2B + 1)⌉ limbs. Decomposition proceeds in reverse
order and chooses zero whenever the remaining prefix can represent the value.

The packed vector d contains the incoming limbs, then the folded limbs, then
zero blocks. The two gadget vectors have disjoint support. All main and fresh
vectors are zero-padded beyond block zero. The [prover](../crates/pgl-range/src/prover.rs)
uses the prefix of A-hat for those commitments and multiplies their MLEs by
eq(r_limb, 0) to account for padding. All MLE indices are MSB first, with
limb bits followed by the ring-vector index and then the coefficient index.

| Nominal mN | Limb counts | Blocks | Extended width | Degree bound on G | Sumcheck rounds |
|---|---|---|---|---|---|
| 2²⁷ | 14 + 17 | 32 | 2²⁶ | 26 | 32 |
| 2³⁰ | 14 + 17 | 32 | 2²⁹ | 29 | 35 |

## The batched sumcheck

Write z for each coefficient MLE, g for each gadget MLE, x = (b, s) for
the limb and remaining coordinates, and P(y) = y³ − y. The initial claim
is that the following polynomial sums to zero over the Boolean cube.

```text
eq(τ, x) [ P(z_d(x)) + Σ_{j=1}^k ρ^j P(z_j(x)) ]
+ eq(τ_tail, s) [ ρ^(k+1) (g_0(b) z_d(x) − z_0(x))
                 + ρ^(k+2) (g'(b) z_d(x) − z'(x)) ]
```

The reconstruction terms omit the limb coordinates from the equality
weight. Summing over the limb index reconstructs each coefficient, while
the padded target contributes only once. The old side opening is absent
from the sumcheck.

[sumcheck.rs](../crates/pgl-range/src/sumcheck.rs) pairs the two halves of
each table to obtain affine polynomials in the next variable. It accumulates
their products directly in the coefficient basis. At each round the verifier
checks the degree bound of four, canonical coefficients and the endpoint
sum against the preceding claim. The next challenge restricts each table
to half its length. Summed over the rounds, this takes O((k + 1) m̂ N) field
operations and O((k + 1) m̂ N) scalar storage.

For the terminal check, the verifier splits the sumcheck point after
log₂(m̂) coordinates. By Lemma 5, evaluation of the coefficients of each
reported ring value at the last log₂(N) coordinates yields the corresponding
scalar z. The verifier evaluates both gadgets separately on the first h
coordinates and checks the full expression above.

## Side update and transcript

The [interactive transcript](../crates/pgl-range/src/transcript.rs) records
the parameters, challenge domain, gadgets, full extension key and public
inputs. Its message and challenge order is

```text
context → (t_d, u_d, u', u_0, …, u_k) → τ, ρ
        → (round polynomial → scalar challenge) repeated μ̂ times
        → (v_RP, v_d, v', v_0, …, v_k) → χ_d, χ', χ_0, …, χ_k
        → G → α
```

The k + 3 independent short challenges come from the configured coefficient
and ℓ₁ ball. The scalar challenges are uniform in ℤq as printed in Figure 5.
The quadratic extension in Table 2 is a separate instantiation. The reference
sends the full coefficients of G and of each round polynomial. It uses no
Fiat–Shamir hash or bit packing. Table 3's communication and security
estimates do not describe this implementation.

The integer update uses checked negacyclic arithmetic and retains coefficient
one on the incoming side witness.

```text
w_RP* = w_RP + χ_d d + χ' w' + χ_0 w_0 + Σ_{j=1}^k χ_j w_j
Δ     = T (1 + γ + γ' + k)
```

Here T denotes the challenge operator bound. The prover checks the actual
norm growth against Δ and both side witnesses against `max_cycles * Δ`.
At depth D from the zero state, the application can check the tighter DΔ
bound with `validate_side_opening`. A norm check alone does not count cycles.

The verifier combines the commitments and both sets of cross-evaluations
with the same coefficients. It checks the degree of G and both endpoints
before sampling α. The next point is (1 − α) r₀ + α r₁ and the new value is
G(α). The [tests](../crates/pgl-range/src/tests.rs) compare every round with
direct Boolean enumeration and separately check the returned opening.
The [profile tests](../crates/pgl-range/tests/paper_range.rs) use both wide
moduli. Full-size dense keys and tables have not been run.
