# pgl-range

This crate implements the base-field folding range proof in ProtogaLattice v4, Figure 5, using the implementation specification from this chat. `prove` and `verify` follow the shared workspace API and return a **deferred range accumulator**. Verification uses public inputs and protocol messages only.

Implemented checks include exact-sum ternary gadget decomposition and zero padding, coefficient/ring MLE consistency, every degree-four sumcheck round, the complete terminal scalar equation, independent challenge requests for each folded vector, and the degree and both endpoint checks for the line polynomial. The prover updates the side witness in the integer ring with checked arithmetic and enforces its norm growth.

The ordered messages are `FirstMessage`, `SumcheckRound`, `TerminalMessage`, and `LineMessage`; `RangeProof` collects them. The protocol absorbs its public parameters, extended key, input accumulators, fresh commitments and incoming side state before its first challenge. Each sumcheck message is checked and absorbed before requesting its next challenge. The supplied transcript is interactive; `ScriptedTranscript` is a deterministic test oracle, not Fiat–Shamir.

The reference computes sumcheck round polynomials by exact evaluation and interpolation at five field points. It limits the extended coefficient table to 1,024 entries and uses the core's prime modulus bound below `2^31`. It does not implement the paper's 70/74-bit arithmetic or the extension-field range-proof variant. It includes no decider or final argument.

The cycle coordinator is responsible for binding the broader protocol context, checking the extended-key prefix against the main key, enforcing the cycle counter, and applying the tighter per-cycle side norm bound. This crate checks the declared global horizon bound. A deferred commitment/evaluation claim is not an independently verified terminal opening.

Run the unit tests from the workspace root:

```sh
cargo test -p pgl-range
```

Tests cover exact gadget intervals, MLE layout, honest multi-update behavior, prover/verifier transcript equality, commitment and evaluation consistency of the generated side witness, invalid input ranges/openings, malformed dimensions, altered sumcheck and line messages, and noncanonical or oversized challenges. These are implementation checks, not a cryptographic security proof.
