# The NONOS 0.9.4 kernel: the proof surface

This page covers what is proved about the 0.9.4 kernel, what changed against 0.9.3.5, and what is not proven.

## The proof surface

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
  L["Cargo.lock<br/>nox_verify at 63d9cbd"] --> NV["verify_slot<br/>nonos-boot-measure/src/gate/slot.rs"]
  FL["flake.lock starks"] --> VN["stale-starks check<br/>tools/nix/vendor.nix"]
  VN --> L
  NV --> BL["loader kernel gate"]
  SRC["src/ functions"] --> EX["verification/extraction<br/>Aeneas"]
  EX --> FM["formal/ Lean model"]
  SRC --> KP["userland/*_proofs<br/>#[path] host tests"]
  FM --> SB["formal/SCOREBOARD.md<br/>scoreboard.py"]
  EX --> SB
```

*Figure 4. What pins the STARK verifier and what ties the proofs to the code. Sources: the files named in each box.*

- The kernel and the loader verify STARK proofs with `nox_verify`, pinned by
  `Cargo.lock` to STARKs
  ([`Cargo.lock:463`](../../Cargo.lock#L463)); the Nix build fails when a lock
  names another commit than `flake.lock`
  ([`tools/nix/vendor.nix:87`](../../tools/nix/vendor.nix#L87 "stale-starks")).
- One slot rule serves every gate and takes proof formats 8 and 7
  ([`nonos-boot-measure/src/gate/slot.rs:30`](../../nonos-boot-measure/src/gate/slot.rs#L30 "ACCEPTED"), [`nonos-boot-measure/src/gate/slot.rs:34`](../../nonos-boot-measure/src/gate/slot.rs#L34 "verify_slot")).
  The soundness of the deployed formats is stated in release rows SC-7 and
  SC-9 ([security rows](../release/0.9.4/security.md)).
- Lean models the admission rule and the v5 path
  ([`formal/Formal/Admission.lean:84`](../../formal/Formal/Admission.lean#L84 "admission"), [`formal/Formal/Nox/AttestSlot.lean:57`](../../formal/Formal/Nox/AttestSlot.lean#L57 "verify")).
  A constant such as the IPC bound is stated in Lean and tested against the
  same source file
  ([`verification/lean/Nonos/Ipc.lean:19`](../../verification/lean/Nonos/Ipc.lean#L19 "maxMessageSize"), [`userland/mechanism_proofs/src/constants/mod.rs:34`](../../userland/mechanism_proofs/src/constants/mod.rs#L34 "limits.rs")).

`formal/scripts/scoreboard.py` reads a built kernel image and sorts each
NONOS function in it by its strongest evidence
([`formal/scripts/scoreboard.py:255`](../../formal/scripts/scoreboard.py#L255 "extracted_functions")).
At a later change ([`formal/SCOREBOARD.md`](../../formal/SCOREBOARD.md)):

| Tier | Functions | Share |
|---|---:|---:|
| Refined to a whole-kernel abstract specification | 0 | 0.0% |
| Extracted, tied by a theorem to the formal/ model | 56 | 0.6% |
| Extracted, with a property theorem | 761 | 8.3% |
| Extracted, no property theorem | 423 | 4.6% |
| Not extracted; its file is in a test or Kani crate | 1521 | 16.6% |
| No evidence | 6377 | 69.8% |

There is no whole-kernel specification; release rows F-5 to F-13 track
it ([formal rows](../release/0.9.4/formal.md)).

## Against 0.9.3.5

| Part | 0.9.3.5 | 0.9.4 on main |
|---|---|---|
| Capsule admission | v4 trailer, path and STARK proof, 111,691 to 116,811 bytes (`git ls-tree -l d9916be8ab^ nonos-data/trust/capsules/`) | v5 native path, 266 bytes, no proof (`git show --stat d9916be8ab`) |
| Kernel and loader | path and STARK proof | unchanged: path and STARK proof |
| Development trailers | taken | v4 only with `nonos-dev-attest`; v1 refused everywhere |
| Kernel stacks | adjacent, no guard page | a guard page below every kernel stack ([0.9.3.5](../release/0.9.3.5.md#the-capsule-spawn-panic-fix)) |
| Formal tiers | five properties in Lean ([0.9.3.5](../release/0.9.3.5.md)) | the scoreboard above, generated from the image |

## What is not proven

- The booted attack suite has not proven kernel replay (no TPM counter under
  QEMU) or chainload (no loader path): row SEC-5 in
  [security rows](../release/0.9.4/security.md).
- No function is refined to a whole-kernel specification (the table above).
- The boot ledger is drawn by no loader path on this commit.
