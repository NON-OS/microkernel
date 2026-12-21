# The NONOS 0.9.4 kernel: capsule spawn, system calls and IPC

This page covers how 0.9.4 admits and spawns a capsule through the trust gate, and how capsules reach the kernel and each other.

## Capsule spawn and the trust gate

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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
  ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29 "spawn_verified")).
- The manifest must carry one signature per algorithm the production policy
  names, Ed25519 and ML-DSA-65
  ([`src/security/capsule_manifest/verify/publisher.rs:34`](../../src/security/capsule_manifest/verify/publisher.rs#L34 "verify_with_publisher_measured"), [`src/security/nonos_id_cert/policy.rs:28`](../../src/security/nonos_id_cert/policy.rs#L28 "NONOS_PRODUCTION_POLICY")).
- Required and optional rights must sit under the publisher ceiling, and the
  installed word is `required | (optional & granted)`
  ([`src/security/capsule_manifest/verify/caps_bits.rs:29`](../../src/security/capsule_manifest/verify/caps_bits.rs#L29 "within_ceiling"), [`src/security/capsule_manifest/verify/caps_bits.rs:45`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps")).
- The request must also sit under the ceiling baked into the image
  ([`src/security/image_ceiling/rule.rs:27`](../../src/security/image_ceiling/rule.rs#L27 "gate")).
- The attestation gate builds the context from the ELF about to run, the
  capabilities about to be granted and the policy epoch, takes a v5 trailer
  only, and folds it to the capsule root compiled into the kernel
  ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:26`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L26 "attest_gate"), [`src/security/capsule_attest/path.rs:72`](../../src/security/capsule_attest/path.rs#L72 "MAGIC_V5"), [`src/security/capsule_attest/layout.rs:20`](../../src/security/capsule_attest/layout.rs#L20 "POLICY_EPOCH"), [`src/security/capsule_attest/policy_root.rs:27`](../../src/security/capsule_attest/policy_root.rs#L27 "ROOT")).

This is native capsule membership: every input of the statement is public,
so the kernel folds the path itself and checks no proof. A v5 trailer is 266
bytes; the leaf binds its slot, so it opens at that slot alone
([STARK attestation](../security/stark-attestation-trailers.md#the-v5-trailer)). The
tree holds 167 capsule trailers (`ls nonos-data/trust/capsules/*.zk_trailer.bin | wc -l`).
A v4 trailer with a STARK proof opens only on a development image built with
`nonos-dev-attest`. The refusal probe spawns four broken trailers: a flipped
byte, an extra capability, the kernel kind and a stale epoch; each must come
back `AttestationRejected`
([`src/userspace/attest_refusal/probe.rs:25`](../../src/userspace/attest_refusal/probe.rs#L25 "run")).

## System calls and IPC

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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
