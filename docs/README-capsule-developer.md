# NØNOS documentation: a capsule developer

The path for a person who writes a program that runs on NØNOS as a capsule:
a signed binary whose manifest declares the capabilities it needs. A
capsule spawned from its manifest starts with no more than its required
capabilities plus the optional ones its grant names ([`src/security/capsule_manifest/verify/caps_bits.rs:45`](../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps")),
and a later grant stays inside what its manifest declares
([`src/syscall/microkernel/capability/grant_rule.rs:48`](../src/syscall/microkernel/capability/grant_rule.rs#L48 "within_envelope")); the sign mask, the
workbench rule and the boot profile can remove more
([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs:58`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L58 "words")).

## Write it

1. [Userland](userland/README.md): what a capsule is and how it goes from
   source to a process.
2. [Writing an app](userland/writing-an-app.md): a windowed app from its
   crate to a window the shell opens by name.
3. [Manifests and capabilities](userland/manifests-and-capabilities.md):
   from `Capsule.mk` to a signed manifest to the capability word.
4. [libc and the Rust runtimes](userland/libc.md) and
   [IPC services](userland/ipc-services.md).
5. [The ABI](abi/README.md) for exact numbers and layouts.

## Sign and ship it

1. [Signing and publisher keys](userland/signing-and-publisher-keys.md):
   the hybrid key pairs, enrollment and what the kernel refuses.
2. [Shipping an app](userland/shipping-an-app.md).
3. [Tests and proofs](contributing/tests-and-proofs.md): the proof crate
   a capsule ships with.

## Send the change

[CONTRIBUTING.md](../CONTRIBUTING.md), [code style](contributing/code-style.md),
[commits](contributing/commits.md), [CI](build/ci.md) and
[review](contributing/review.md).
