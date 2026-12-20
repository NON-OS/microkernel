# The NONOS 0.9.4 kernel

The kernel of NONOS 0.9.4, as it stands on `main`, is covered here: how a
boot reaches it, how it admits a capsule, how capsules talk, what is proved
about it and what changed against 0.9.3.5. Every statement names the code,
the test or the generated file it comes from. The release rows that decide
whether 0.9.4 ships are in [the 0.9.4 release table](../release/0.9.4/README.md).

## In five sentences

The kernel is a capability microkernel in Rust that runs in ring 0; drivers,
services and apps run in ring 3 as signed capsules ([the architecture](architecture.md)).
The UEFI loader admits a kernel only when its hybrid Ed25519 and ML-DSA-65
signature and its attestation trailer both hold, and resets the machine
otherwise. The kernel admits a capsule only when its signed manifest, its
publisher certificate, the image capability ceiling and its v5 attestation
path all hold. Every system call passes one dispatcher that checks the
capability the call needs. IPC is the only channel between capsules, with a
capability check, a route check and a bounded inbox on every message.

## The boot chain

```mermaid
flowchart TD
  A["efi_main<br/>nonos-bootloader/src/main.rs"] --> B["run_verified_boot<br/>entry/pipeline.rs"]
  B --> C["verify_kernel_crypto<br/>kernel_verify/verify.rs"]
  C --> D["verify_hybrid_signature<br/>Ed25519 and ML-DSA-65"]
  C --> E["attests_under<br/>kernel_verify/self_attest_check.rs"]
  E --> F["attest_kernel<br/>boot/attestation/kernel_gate.rs"]
  F -- refused --> R["fatal_reset"]
  F -- admitted --> G["jump_to_kernel<br/>handoff/jump/entry.rs"]
  G --> H["kernel_entry<br/>src/nonos_main.rs"]
  H --> I["init_handoff<br/>src/boot/handoff/api/init.rs"]
  I --> J["microkernel_main<br/>check_bootloader"]
  J --> K["run_init<br/>src/userspace/init/entry.rs"]
  K --> L["spawn_ramfs_capsule<br/>the first capsule"]
```

*Figure 1. From firmware to the first capsule. Sources: the files named in each box.*

1. The firmware calls `efi_main`, which hands over to the verified boot
   sequence: load, crypto check, attestation, ELF parse, rollback commit,
   handoff ([`nonos-bootloader/src/main.rs:27`](../../nonos-bootloader/src/main.rs#L27 "efi_main"), [`nonos-bootloader/src/entry/pipeline.rs:28`](../../nonos-bootloader/src/entry/pipeline.rs#L28 "run_verified_boot")).
2. `verify_kernel_crypto` checks the size and footer, hashes the kernel,
   checks the signature and then the attestation trailer
   ([`nonos-bootloader/src/kernel_verify/verify.rs:32`](../../nonos-bootloader/src/kernel_verify/verify.rs#L32 "verify_kernel_crypto")).
   A hybrid signature is valid only when both halves are
   ([`nonos-bootloader/src/kernel_verify/signature_hybrid.rs:41`](../../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L41 "signature_valid")).
3. `attests_under` refuses a zero root, parses the v4 trailer, folds the
   depth-8 path and checks the STARK proof of the same slot
   ([`nonos-bootloader/src/kernel_verify/self_attest_check.rs:20`](../../nonos-bootloader/src/kernel_verify/self_attest_check.rs#L20 "attests_under"), [`nonos-bootloader/tools/embed-trailer/tests/kernel_self_attest_poc.rs:29`](../../nonos-bootloader/tools/embed-trailer/tests/kernel_self_attest_poc.rs#L29 "DEPTH")).
4. `attest_kernel` resets the machine when the trailer is missing or
   refused, in every build mode
   ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:34`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34 "attest_kernel"), [`nonos-bootloader/src/boot/attestation/kernel_gate.rs:62`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset")).
5. `jump_to_kernel` enters `kernel_entry`, which checks the handoff block:
   pointer, magic, version, size and security fields
   ([`nonos-bootloader/src/handoff/jump/entry.rs:30`](../../nonos-bootloader/src/handoff/jump/entry.rs#L30 "jump_to_kernel"), [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry"), [`src/boot/handoff/api/init.rs:51`](../../src/boot/handoff/api/init.rs#L51 "init_handoff")).
6. `microkernel_main` checks the loader that started it and refuses an
   unchecked one before init runs
   ([`src/kernel_core/init/entry/microkernel_main.rs:32`](../../src/kernel_core/init/entry/microkernel_main.rs#L32 "refuse_unchecked_loader"), [`src/security/boot/loader_check/run.rs:28`](../../src/security/boot/loader_check/run.rs#L28 "check_bootloader")).
7. `run_init` starts the system capsules in order, ramfs first
   ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init"), [`src/fs/ramfs_capsule/spawn.rs:42`](../../src/fs/ramfs_capsule/spawn.rs#L42 "spawn_ramfs_capsule")).

The kernel does not check its own trailer again: `src/security/kernel_attest.rs`
says that nothing in the kernel calls it
([`src/security/kernel_attest.rs:23`](../../src/security/kernel_attest.rs#L23)).

The verified-boot ledger is the loader screen for these checks: five lines,
one per check, in the order the loader runs them, that only show what the
loader found and decide nothing
([`nonos-bootloader/src/display/boot/ledger/model.rs:51`](../../nonos-bootloader/src/display/boot/ledger/model.rs#L51 "LINES")). On this
commit the loader does not fill it (`tools/nonos-media/README.md`, open
items).

## Capsule spawn and the trust gate

```mermaid
flowchart TD
  S["spawn_verified<br/>runner/verified.rs"] --> P["preflight run<br/>runner/preflight.rs"]
  P --> M["verify_with_publisher_measured<br/>capsule_manifest/verify/publisher.rs"]
  M --> W["within_ceiling<br/>publisher certificate"]
  P --> IC["image_ceiling gate<br/>image_ceiling/rule.rs"]
  P --> AG["attest_gate<br/>runner/attest_gate.rs"]
  AG --> CA["check_against<br/>capsule_attest/path.rs"]
  CA -- "v5 path folds to ROOT" --> IN["install_caps<br/>runner/install/install_caps.rs"]
  CA -- "any other trailer" --> X["AttestationRejected"]
  W -- over --> X2["CapsExceedCeiling"]
  IC -- over --> X3["ImageCeiling"]
```

*Figure 2. The checks a capsule passes before it runs. Sources: `src/kernel_core/process_spawn/capsule_spawn/runner/`, `src/security/`.*

- `spawn_verified` takes the capabilities to install from the verified
  manifest, never from the request
  ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:28`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L28 "spawn_verified")).
- The manifest must carry one signature per algorithm the production policy
  names, Ed25519 and ML-DSA-65
  ([`src/security/capsule_manifest/verify/publisher.rs:60`](../../src/security/capsule_manifest/verify/publisher.rs#L60 "verify_with_publisher_measured"), [`src/security/nonos_id_cert/policy.rs:28`](../../src/security/nonos_id_cert/policy.rs#L28 "NONOS_PRODUCTION_POLICY")).
- Required and optional rights must sit under the publisher ceiling, and the
  installed word is `required | (optional & granted)`
  ([`src/security/capsule_manifest/verify/caps_bits.rs:29`](../../src/security/capsule_manifest/verify/caps_bits.rs#L29 "within_ceiling"), [`src/security/capsule_manifest/verify/caps_bits.rs:45`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps")).
- The request must also sit under the ceiling baked into the image
  ([`src/security/image_ceiling/rule.rs:27`](../../src/security/image_ceiling/rule.rs#L27 "gate")).
- The attestation gate builds the context from the ELF about to run, the
  capabilities about to be granted and the policy epoch, takes a v5 trailer
  only, and folds it to the capsule root compiled into the kernel
  ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:27`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L27 "attest_gate"), [`src/security/capsule_attest/path.rs:72`](../../src/security/capsule_attest/path.rs#L72 "MAGIC_V5"), [`src/security/capsule_attest/layout.rs:20`](../../src/security/capsule_attest/layout.rs#L20 "POLICY_EPOCH"), [`src/security/capsule_attest/policy_root.rs:27`](../../src/security/capsule_attest/policy_root.rs#L27 "ROOT")).

This is native capsule membership: every input of the statement is public,
so the kernel folds the path itself and checks no proof. A v5 trailer is 266
bytes; the leaf binds its slot, so it opens at that slot alone
([STARK attestation](../security/stark-attestation.md#the-v5-trailer)). The
tree holds 167 capsule trailers (`ls nonos-data/trust/capsules/*.zk_trailer.bin | wc -l`).
A v4 trailer with a STARK proof opens only on a development image built with
`nonos-dev-attest`. The refusal probe spawns four broken trailers: a flipped
byte, an extra capability, the kernel kind and a stale epoch; each must come
back `AttestationRejected`
([`src/userspace/attest_refusal/probe.rs:25`](../../src/userspace/attest_refusal/probe.rs#L25 "run")).

## System calls and IPC

```mermaid
flowchart LR
  U["capsule<br/>ring 3"] --> D["dispatch<br/>syscall/contract/dispatch.rs"]
  D -- "no capability" --> E1["EPERM"]
  D --> SND["send_with_correlation<br/>syscall/microkernel/ipc/send.rs"]
  SND -- "len 0 or over 1 MiB" --> E2["EINVAL"]
  SND --> EP["caller_satisfies_endpoint<br/>send_caps.rs"]
  EP --> RT["kernel_route_ipc_corr<br/>ipc/kernel_ipc.rs"]
  RT --> RG["route_admits<br/>ipc/route_gate.rs"]
  RG -- refused --> E3["EACCES"]
  RG --> Q["try_enqueue_strict<br/>ipc/nonos_inbox/enqueue.rs"]
  Q -- full --> E4["EAGAIN"]
  Q --> V["receiver inbox"]
```

*Figure 3. One IPC send. Sources: `src/syscall/`, `src/ipc/`.*

- The ABI has 232 system calls (2026-12-20); the registry counts them
  ([`src/syscall/abi/index.rs:36`](../../src/syscall/abi/index.rs#L36 "COUNT")).
- `dispatch` resolves the capability each call needs and returns EPERM when
  the caller lacks it ([`src/syscall/contract/dispatch.rs:35`](../../src/syscall/contract/dispatch.rs#L35 "dispatch")).
  The IPC calls need `can_ipc`
  ([`src/syscall/contract/cap_table/mk_ipc.rs:63`](../../src/syscall/contract/cap_table/mk_ipc.rs#L63 "can_ipc")).
- A send of zero bytes or more than `MAX_MESSAGE_SIZE`, 1 MiB, is refused
  before any copy
  ([`src/syscall/microkernel/ipc/send.rs:42`](../../src/syscall/microkernel/ipc/send.rs#L42 "send_with_correlation"), [`src/ipc/nonos_channel/limits.rs:26`](../../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE")).
- The caller must hold every right the endpoint requires, `held & required == required`
  ([`src/syscall/microkernel/ipc/send_caps.rs:40`](../../src/syscall/microkernel/ipc/send_caps.rs#L40 "caller_satisfies_endpoint"), [`src/services/registry/policy.rs:84`](../../src/services/registry/policy.rs#L84 "caps_admit")).
- The route check runs last
  ([`src/ipc/kernel_ipc.rs:31`](../../src/ipc/kernel_ipc.rs#L31 "kernel_route_ipc_corr"), [`src/ipc/route_gate.rs:28`](../../src/ipc/route_gate.rs#L28 "route_admits")).
- An inbox holds 1,024 messages by default, at most 16 MiB, and all inboxes
  together at most 96 MiB; a full inbox answers EAGAIN
  ([`src/ipc/nonos_inbox/registry.rs:36`](../../src/ipc/nonos_inbox/registry.rs#L36 "DEFAULT_INBOX_CAPACITY"), [`src/ipc/nonos_inbox/budget/limits.rs:21`](../../src/ipc/nonos_inbox/budget/limits.rs#L21 "INBOX_BYTES_MAX"), [`src/ipc/nonos_inbox/budget/limits.rs:20`](../../src/ipc/nonos_inbox/budget/limits.rs#L20 "TOTAL_BYTES_MAX"), [`src/ipc/nonos_inbox/enqueue.rs:29`](../../src/ipc/nonos_inbox/enqueue.rs#L29 "try_enqueue_strict")).

## The proof surface

```mermaid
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
