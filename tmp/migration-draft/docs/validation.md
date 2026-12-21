# Reference validation — 18 December 2026

Source manuscript SHA-256 verified locally: `4c9536f1b9d0c25eac7722be67ffa1de3b9633fe15b3e6bf8167c92cd20ee3b6`.

Tested with Rust 1.95.0 and Cargo 1.95.0 on the local macOS host. No third-party Rust dependency or network access was required for the workspace build.

| Check | Result |
|---|---|
| `cargo test --workspace --locked --offline` | 29 tests passed: core 10, Fold 6, Boot 4, RP 6, cycle 3 |
| `cargo run -p pgl-cycle --example two_cycles` | Two matching prover/verifier state transitions and matching transcript traces |
| `cargo fmt --all -- --check` | Passed |
| `cargo doc --workspace --no-deps --locked --offline` | Built all five crate documentation sets |
| `git diff --check` | Passed for tracked edits |

The two-cycle fixture uses `q=97`, `N=4`, two witness ring elements and one fresh input per cycle. The first cycle has main/side integer norms `1/2`; the second has `1/3`. The output is a pending main accumulator and pending range accumulator. No terminal decision is performed.

Crate tests additionally cover degree-five multifolding and bootstrapping, nonconstant ring challenges, a nonzero positive bootstrap correction, polynomial ideal certificates, coefficient/ring MLE compatibility, and modified or malformed protocol messages. A quotient mutation is tested according to deferred-statement semantics, rather than incorrectly requiring every false deferred relation to be rejected immediately.

These are functional and algebraic checks for the reference implementation. The fixture key and scripted challenge tape do not provide cryptographic security. No extractor, large-parameter benchmark, final proof system or concrete security estimate is claimed by this validation.
