# Repository packaging

Prepared on 18 December 2026 from the completed ProtogaLattice v4 review of 15 December and SuperNeo integration investigation of 16 December.

The repository includes the authored reviews and specifications, exact-check scripts and saved results, transcribed parameters, recorded estimator inputs/outputs and source-version metadata. It adds a repository index, a decider explanation, a standard-library check runner, a pinned estimator fetch command, and a GitHub Actions workflow for the existing algebra checks.

Packaging changes are limited to relative/public source links, removal of workstation-specific paths from source references, a portable `SAGE` executable default, explicit estimator fetching rather than vendoring, and clarification of the terminal-opening-verifier terminology. The recorded raw estimator JSONL files and CSV are unchanged. The source checks run in a temporary directory to preserve the saved evidence.

Source manuscripts, third-party paper copies, screenshots, extracted PDF text, local runtime caches, historical execution logs, and the original workspace's agent configuration are not included. The source-version hashes are retained. Nothing in this packaging adds a complete prover, an extractor implementation, a final argument system or a new security claim.
