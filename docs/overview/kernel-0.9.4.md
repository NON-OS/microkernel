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

## Parts

- [The boot chain](kernel-0.9.4-boot.md)
- [Capsule spawn and the trust gate, system calls and IPC](kernel-0.9.4-spawn-and-ipc.md)
- [The proof surface, the changes against 0.9.3.5, and what is not proven](kernel-0.9.4-proofs.md)
