# Capabilities: Granting and revoking

Part of [Capabilities](capabilities.md).

## Granting and revoking

- At spawn, `install_spawn` installs the mask from the verified manifest, once;
  a second call is refused ([`src/process/caps/calls.rs:100-112`](../../src/process/caps/calls.rs#L100-L112 "install_spawn")). The mask never comes
  from the `requested_caps` of the spawn site, which is only an upper bound for
  optional bits
  ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:25-26`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L25-L26 "requested_caps")). The
  word is every required bit plus the optional bits the spawn site asked for, as
  `install_caps` computes, and both sets must lie under the [capability
  ceiling](../overview/glossary-boot-root-record.md#capability-ceiling), the
  `allowed_caps_ceiling` of the publisher identity certificate, which
  `within_ceiling` checks
  ([`src/security/capsule_manifest/verify/caps_bits.rs:29-47`](../../src/security/capsule_manifest/verify/caps_bits.rs#L29-L47 "within_ceiling")). A spawn site that
  asks for a bit the manifest does not declare is refused with
  `GrantOutsideManifest` ([`src/security/capsule_manifest/verify/caps.rs:40-43`](../../src/security/capsule_manifest/verify/caps.rs#L40-L43 "GrantOutsideManifest")).
- The [boot profile](../overview/glossary-amnesic-boot.md#boot-profile) trims that word
  before it is installed: `caps` removes `Network` when the profile runs no
  network
  (`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:48-55`).
- Every new process first inherits the bits of its parent limited to `AMBIENT_CAPS`,
  which is `CoreExec`, `IPC` and `Memory`
  ([`src/process/core/table/ambient.rs:29-30`](../../src/process/core/table/ambient.rs#L29-L30 "Memory")); a verified capsule then gets the
  mask of its manifest, and a Linux guest an empty one. A compile time assertion
  keeps hardware, `Admin`, `Debug`, graphics, `SpawnBroker`, `DeviceSecret`,
  `InputConsumer`, `CameraCapture`, `MicrophoneCapture`, `ScreenCapture`,
  `UserFiles`, `AcpiOwner`, `PolicyPush` and `PowerControl` out of that set
  ([`src/process/core/table/ambient.rs:55-68`](../../src/process/core/table/ambient.rs#L55-L68 "PowerControl")).
- `MkCapGrant(pid, mask)` needs `Admin`, the caller must hold every bit it
  grants, and every bit must lie inside the envelope of the target, the
  required and optional bits of its manifest under the image ceiling, recorded at spawn
  (`grant_rule::grant_decision`, `src/process/caps_envelope.rs`); `grant` then
  mints a new token with the bits added ([`src/process/caps/calls.rs:41-48`](../../src/process/caps/calls.rs#L41-L48 "grant")).
- `MkCapRevoke(pid, mask)` lets a process drop its own bits with a valid
  token alone. Revoking from another process needs `Admin` and being init or
  the parent of the target, and a process that owns the compositor, the input
  router, policy or a net stack service answers to init alone
  (`grant_rule::revoke_decision`, `capability/revoke_target.rs`). `revoke` raises the
  revocation epoch of the target and mints a token without the bits, so any copy of the old
  token fails `check_revocation_epoch` ([`src/process/caps/calls.rs:52-61`](../../src/process/caps/calls.rs#L52-L61 "revoke")).
- A grant or revoke that is refused, or that names a process that does not
  exist, answers `EPERM` and changes nothing
  ([`src/syscall/microkernel/capability/handlers.rs:36`](../../src/syscall/microkernel/capability/handlers.rs#L36 "sys_cap_grant"),
  [`src/syscall/microkernel/capability/handlers.rs:59`](../../src/syscall/microkernel/capability/handlers.rs#L59 "sys_cap_revoke")).
  `call_refusal` in nonos_libc puts what each call needed in plain words
  ([`userland/libc/src/caps/call_refusal.rs:59`](../../userland/libc/src/caps/call_refusal.rs#L59 "call_refusal")).
- `MkCapCheck(pid, mask)`, served by `sys_cap_check`, returns 1 when that pid
  holds every bit of the mask and 0 otherwise. It answers a caller only about
  its own thread group, about a process it has taken a message from (a server
  gating the sender of a request), or when the caller holds AttestRead or
  ProcessControl, as ProcStat does; any other caller gets `ERRNO_PERM`
  ([`src/syscall/microkernel/capability/handlers.rs:96-116`](../../src/syscall/microkernel/capability/handlers.rs#L96-L116 "sys_cap_check"),
  `src/syscall/microkernel/capability/check_gate.rs`,
  `src/syscall/microkernel/capability/heard.rs`).

## Groups and delegation in the ABI file

`abi/caps.toml` also names four groups, `BASIC`, `SERVICE`, `OPER` and
`GRAPHICS_SERVICE`, which the file describes as the masks real capsules in this
tree are spawned with ([`abi/caps.toml:71-84`](../../abi/caps.toml#L71-L84 "GRAPHICS_SERVICE")), and a `[delegation]` table of
what one group may hand to another, such as `OPER_to_SERVICE`
([`abi/caps.toml:91-93`](../../abi/caps.toml#L91-L93 "OPER_to_SERVICE")). These are published policy. The kernel does not read
them, and the syscall check calls only the five checks above.

## What capabilities do not cover

A capability says what kind of call a process may make, not whom it may talk to.
The [held endpoints](../overview/glossary-hardware-broker.md#held-endpoint) and the [peer
list](../overview/glossary-peer-list.md#peer-list) on [IPC](ipc.md) add that. `IO`,
`Hardware` and `Entropy` gate nothing on 2026-12-20; [`nonos_cap_audit_checks.py:34`](../../tools/nonos_cap_audit_checks.py#L34 "UNENFORCED")
lists the three. `Keyring` gates only kernel clients that nothing calls
([`capability.rs:30`](../../src/security/keyring_capsule/capability.rs#L30 "gate_caller")). A capability check is only as good as the
process isolation under it; [Capsule
isolation](../security/capsule-isolation.md) covers that side.
