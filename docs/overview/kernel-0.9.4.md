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
signature ([`nonos-bootloader/src/kernel_verify/signature_hybrid.rs:45`](../../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L45 "signature_valid"))
and its attestation trailer ([kernel_gate.rs:34](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34 "attest_kernel"))
both hold, and resets the machine otherwise
([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:53`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L53 "fatal_reset")).
The kernel admits a capsule only when its signed manifest, its publisher
certificate ([`src/security/capsule_manifest/verify/publisher.rs:34`](../../src/security/capsule_manifest/verify/publisher.rs#L34 "verify_with_publisher_measured")),
the image capability ceiling ([rule.rs:27](../../src/security/image_ceiling/rule.rs#L27 "gate"))
and its v5 attestation path ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:26`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L26 "attest_gate"))
all hold. Every system call passes one dispatcher that checks the capability
the call needs ([dispatch.rs:35](../../src/syscall/contract/dispatch.rs#L35 "dispatch")).
IPC is the only channel between capsules, with a capability check
([send_caps.rs:40](../../src/syscall/microkernel/ipc/send_caps.rs#L40 "caller_satisfies_endpoint")),
a route check ([route_gate.rs:28](../../src/ipc/route_gate.rs#L28 "route_admits"))
and a bounded inbox ([enqueue.rs:29](../../src/ipc/nonos_inbox/enqueue.rs#L29 "try_enqueue_strict"))
on every message.

## Parts

- [The boot chain](kernel-0.9.4-boot.md)
- [Capsule spawn and the trust gate, system calls and IPC](kernel-0.9.4-spawn-and-ipc.md)
- [The proof surface, the changes against 0.9.3.5, and what is not proven](kernel-0.9.4-proofs.md)
