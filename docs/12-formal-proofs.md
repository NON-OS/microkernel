# 12. Formal proofs

NONOS proves its security core in Lean 4 at three depths. A whole-system
model in `formal/` puts capsules, capability words, tokens, page mappings,
frame ownership, surfaces and IPC into one state and proves five properties
of every state reachable from boot. Proofs in `verification/lean` each check
one mechanism. Proofs in `verification/extraction` hold of the Lean
translation of the Rust modules they extract, and of nothing outside them. No theorem is claimed for the kernel as a
whole, and none is a pass: a row passes only with booted evidence.

## 12.1 The three depths

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    r["Rust kernel and capsules<br/>src/, userland/"]:::ring0
    x["verification/extraction<br/>Rust translated to Lean"]:::trusted
    m["formal/<br/>whole-system state machine"]:::trusted
    v["verification/lean<br/>one mechanism each"]:::trusted
    h["five headline theorems<br/>every reachable state"]:::trusted
    a["assumptions<br/>Platform fields, holes, one CPU"]:::refused
    r -->|"compiled code translated"| x
    x -->|"cap table equals the model"| m
    v -->|"lemmas cited, not reproved"| m
    m --> h
    a -.->|"assumed, not proved"| h
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

Every headline theorem is stated for every platform and every state in
`Reachable`, the closure of `Step` from boot
([`Step.lean:274`](../formal/Formal/Step.lean#L274 "Reachable")); capability
monotonicity only under the shipped grant rule (`GrantRule.targetEnvelope`).

| Theorem | States |
|---|---|
| capability monotonicity | under the shipped grant rule, a live capsule holds nothing outside its manifest under the image ceiling, its publisher ceiling and its spawn envelope ([`Headline.lean:33`](../formal/Formal/Headline.lean#L33 "capability_monotonicity")) |
| admission soundness | a live capsule was admitted with a verifying Ed25519 and ML-DSA-65 publisher signature under unrevoked keys ([`Headline.lean:104`](../formal/Formal/Headline.lean#L104 "admission_soundness")) |
| syscall-gate completeness | a handler runs only for a token of its own capsule, of the current epoch, whose allowlist permits the call ([`Headline.lean:129`](../formal/Formal/Headline.lean#L129 "syscall_gate_completeness")); a call outside the word it holds leaves the state unchanged or tears the caller down ([`Headline.lean:145`](../formal/Formal/Headline.lean#L145 "syscall_outside_allowlist_denied")) |
| W^X preservation | no reachable state maps a page writable and executable ([`Headline.lean:198`](../formal/Formal/Headline.lean#L198 "wx_preservation")) |
| isolation preservation | two capsules share a frame only as views of one surface; a private frame is mapped once ([`Headline.lean:268`](../formal/Formal/Headline.lean#L268 "isolation_preservation")) |

The headline theorems rest on `propext` and `Quot.sound` alone; the model
declares no axiom and holds no `sorry`, and CI fails on either.

## 12.2 The extracted code and the capability core

The extracted `cap_table::is_allowed` is proved to return what the model
allows, for every syscall, launcher flag and token with no expiry
(`t.expires_at_ms = none`, as every process token has) ([`verification/extraction/lean/NonosExtraction/CapTableRefinement.lean:52`](../verification/extraction/lean/NonosExtraction/CapTableRefinement.lean#L52 "is_allowed_is_the_model")).
In the extracted tier a panic or an overflow is an error result the theorem
must rule out. Over the capability core specification, not the code,
noninterference holds for a separated set `D`: given `Sep`, `MapSep` and
`Owned` at both starts, outsiders taking any steps and members making the
same calls in both runs, `D` sees the end states alike; the allocation and
timing channels are outside it ([`Noninterference.lean:92`](../formal/Formal/Cap/Noninterference.lean#L92 "noninterference")).
Each property, its theorems and its premises are listed in
[formal properties](release/0.9.4/formal-properties.md).

## 12.3 Limits

- The model computes no cryptography: signature checks and revocation are
  parameters, so a theorem says the check ran and passed, not that a
  signature cannot be forged.
- Inline assembly, model-specific registers, raw pointers and linker symbols
  are extraction holes, each trusted and stated
  ([holes](../verification/extraction/holes.md)).
- One processor: multicore is not proved. Cache and TLB management and
  timing channels are not modelled.
- The boot chain and the DMA broker are models, not proofs of the Rust.
- W^X takes `perm.wx = false` as a premise of each mapping step; that every
  leaf writer refuses W+X is held by source pins, not by the model.
- Capsules only: kernel-created processes, threads and foreign Linux peers
  are outside the model.
- The compiler is trusted to compute what the model computes, stated per
  theorem in `formal/assumptions.json`.
- More: [formal model](../formal/README.md), [its limits](../formal/depth/limits.md),
  [verification](../verification/README.md).

## 12.4 Check it yourself

```
cd formal
lake build                                # every theorem checks
scripts/check_axioms.sh                   # axiom closure of every headline theorem
python3 -I scripts/gen_tables.py --check  # tables match the Rust
```
