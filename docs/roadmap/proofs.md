# Proofs and receipts

Code: `nonos_receipt`, `nonos_receipt_check`, `attest_receipt`,
`agentproof_receipt`, `capsule_attest`, `nonos-verify`, `verification/`.

## What exists

The boot chain is signed with Ed25519 and ML-DSA-65; every capsule carries
a STARK checked before it runs; admissions are measured into PCR 14; live
attestation; signed agent receipts; `nonos-verify` for releases.

## The receipt chain

One format links the sealed-test hash, the source commit, the build
digest, the admission event in PCR 14, the test results, the thought
receipts that wrote the code (model, adapters, seed, inputs, outputs) and
the machine TPM quote. A change to any byte makes the check fail and
name the step that broke. The format is specified in
`abi/receipt_chain.md`.

AI work is proved by deterministic re-execution: a third party re-runs the
recorded task and compares byte for byte. It is not a zero-knowledge proof
and is never described as one.

## Release gates

| Row | Gate |
|---|---|
| P1 | the proof panel: every running program has a row with its kind, proof, capabilities and digest |
| P2 | the receipt of an application names every step; one changed byte breaks it |
| P3 | `nonos-verify <receipt>` works offline on NØNOS, Linux and macOS |
| P4 | every seal on the desktop opens a receipt P3 accepts |
| P5 | a recorded task re-run by a third party matches byte for byte |
| P6 | a proof bundle posted publicly verifies on the machine of someone else |
| P7 | prover time, proof size and security bits published from a booted image |
| L1 | Lean over the extracted code: the receipt chain, the agent box rules (sealed tests, worktree, spend), thought fork isolation, the recall filter, Mesh pairing, the checks of stage 1; no `sorry`, no `admit`, no new axiom |
