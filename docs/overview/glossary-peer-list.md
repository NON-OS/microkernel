# Glossary: Peer list

Part of [Glossary](glossary.md).

## Peer list

A kernel table that holds a named capsule to the endpoints listed for it,
whatever its capabilities admit; a capsule not on it is unaffected. In this
release it has one row: the Shield prover may send only to `shield.core`.
Explained in [IPC](../kernel/ipc.md#who-may-send-to-whom). Code:
[`src/services/registry/peers.rs:30`](../../src/services/registry/peers.rs#L30 "shield_prover").

## Policy root

The 32-byte root of the capsule attestation tree, written by the
enrollment of the capsule set by the seal and compiled into the kernel. The spawn gate tries
every capsule trailer against it first, then against any developer roots
enrolled on this machine. Explained in [STARK
attestation](../security/stark-attestation-trailers.md#three-trees). Code:
[`src/security/capsule_attest/policy_root.rs:27`](../../src/security/capsule_attest/policy_root.rs#L27 "ROOT"),
[`src/security/capsule_attest/verify.rs:42`](../../src/security/capsule_attest/verify.rs#L42 "verify_measured").

## Policy store

The policy service, `capsule_policy`, on port 4108: a typed key-value store of
system-wide settings such as the keyboard layout, the default network and `Keep
data across reboots`. Settings and setup write it and other capsules read it
through `nonos_policy_client`; it holds the values in memory and, on a machine
that keeps data, writes the kept ones to disk about a second after the last
change. Explained in [Settings](../using/settings.md#how-long-a-change-lasts).
Code: [`userland/capsule_policy/Capsule.mk:12`](../../userland/capsule_policy/Capsule.mk#L12 "4108"),
[`userland/capsule_policy/src/keep/tick.rs:30`](../../userland/capsule_policy/src/keep/tick.rs#L30 "QUIET_MS").

## Proof crate

A host Rust crate, mostly a `userland/*_proofs` directory, that compiles
shipping kernel or capsule source through `#[path]` and tests it on the build
machine. `nix flake check` runs each one that has a `Cargo.lock` as
`proofs-<name>`: the tests in release with overflow checks on, then clippy with
warnings denied, except for the crates still listed as not lint clean. Explained
in [Tests and proofs](../contributing/tests-and-proofs-proof-crates.md#proof-crates). Code:
[`tools/nix/checks.nix:124`](../../tools/nix/checks.nix#L124 "proofs-").

## Publisher

Whoever holds a NONOS ID certificate and the keys it names, and signs capsule
manifests with them; the namespace of a manifest must match one of the
namespace globs of the certificate. A capsule under `systems.nonos` is in the enrolled tier and any
other in the publisher tier, and both must still pass the attestation trailer
check. Explained in [Signing and publisher
keys](../userland/signing-and-publisher-keys.md#publishers-outside-the-project).
Code: [`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:22`](../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L22 "classify").

## Reply inbox

The kernel-owned inbox the spawn path registers for each capsule under the name
of its reply endpoint. The capsule answers the round trips of the kernel there.
The answers to its own `MkIpcCall` requests arrive in `answers.<pid>`, which it
owns, and only one that carries the correlation token of the call is delivered.
Explained in [IPC](../kernel/ipc.md#the-model). Code:
[`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:129`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L129 "run"),
[`src/syscall/microkernel/ipc/reply_inbox.rs:26`](../../src/syscall/microkernel/ipc/reply_inbox.rs#L26 "for_pid").

## Role

A named colour a widget draws with, such as `surface`, `muted` or `focus_ring`,
worked out from the five seeds of the theme in force. There are 26 ([table.rs:24](../../userland/toolkit/src/theme/roles/table.rs#L24 "Roles"));
`theme::roles()` returns them ([cache.rs:31](../../userland/toolkit/src/theme/roles/cache.rs#L31 "roles")), and the host proofs hold each ink to its contrast
floor on every ground it can be drawn on, in every theme. An app uses roles,
never a colour literal. Explained in
[Colours](../userland/design-system/colours.md#roles). Code:
[`userland/toolkit/src/theme/roles/table.rs:24`](../../userland/toolkit/src/theme/roles/table.rs#L24 "Roles").

## Rollback floor

How far the TPM NV counter at 0x01000022 has risen above its base at 0x01000023
([floor.rs:37](../../src/security/tpm/boot_reads/floor.rs#L37-L38 "ROLLBACK_INDEX")); the older pair at
0x01000020 and 0x01000021 is carried across ([old_pair.rs:29](../../nonos-bootloader/src/security/tpm_nv/old_pair.rs#L29-L30 "OLD_COUNTER")).
The loader raises it to each admitted kernel rollback index and, in every mode
but Development, refuses a kernel whose index is below it; on a measured boot
the kernel holds the epoch of the boot-root record to the same floor. Explained in
[Rollback protection](../security/rollback-protection.md#where-the-floor-lives).
Code: [`src/security/tpm/boot_reads/floor.rs:17`](../../src/security/tpm/boot_reads/floor.rs#L17 "floor").
