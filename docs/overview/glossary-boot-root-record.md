# Glossary: Boot-root record

Part of [Glossary](glossary.md).

## Boot-root record

The 104-byte file `boot_root.approval` on the ESP: the bootloader tree root
and an epoch, the release rollback index, signed with the device policy key,
ECDSA P-256. The kernel checks its loader slot under that root and the epoch
against the TPM rollback floor; with no TPM log to replay, it hashes the
loader file it was handed instead and checks the epoch against a floor of 0.
Explained in [Measured boot and the
TPM](../security/measured-boot-and-tpm-loader-check.md#the-kernel-checks-its-loader). Code:
[`nonos-boot-measure/src/record/mod.rs:38`](../../nonos-boot-measure/src/record/mod.rs#L38 "RECORD_LEN"),
[`nonos-boot-measure/src/gate/verdict.rs:49`](../../nonos-boot-measure/src/gate/verdict.rs#L49 "measured").

## Build profile

<a id="profile"></a>The kind of image `profile` in `nonos.toml` selects: standard, server, hardened, airgapped, qemu, dev or core, or one of the test profiles such as selftest, gauntlet and lab. It fixes the kernel features, what is taken out of the binary (capsule output to the serial console for hardened, that and every network feature for airgapped) and the weakest loader policy allowed, so it decides what an image can ever do. The hardened and airgapped build profiles are not the Hardened and Air-Gapped boot entries, which are boot profiles chosen in the boot menu at each boot. Explained in [Profiles](../build/profiles.md). Code: [`tools/nix/config.nix:109`](../../tools/nix/config.nix#L109 "profiles").

## Capability

One named right, one bit of a 64-bit word. The kernel defines 52, from
`CoreExec` at bit 0 to `Enrol` at bit 51 ([defs.rs:101](../../src/capabilities/types/defs.rs#L101 "Enrol")), and checks the bits of the caller
before it runs a system call; `IO` and `Hardware` enforce nothing. Explained in
[Capabilities](../kernel/capabilities-what-each-bit.md#what-each-bit-admits),
with every bit in [Capabilities ABI](../abi/capabilities.md). Code:
[`src/capabilities/types/defs.rs:20`](../../src/capabilities/types/defs.rs#L20 "CoreExec"), [`abi/caps.toml:5`](../../abi/caps.toml#L5 "bits").

## Capability ceiling

The most capability bits something may hold. A publisher NONOS ID certificate
carries one, and the spawn gate refuses a manifest whose required or optional
bits go past it. Each build also writes an image-wide ceiling into the kernel,
and on 2026-12-20 a capsule above it is refused at spawn with `[CEILING] refused`
and refused at install. Explained in
[Profiles](../build/profiles.md#the-image-capability-ceiling). Code:
[`src/security/capsule_manifest/verify/caps.rs:25`](../../src/security/capsule_manifest/verify/caps.rs#L25 "check_ceiling"),
[`src/security/image_ceiling/admits.rs:46`](../../src/security/image_ceiling/admits.rs#L46 "CEILING").

## Capability token

The kernel record of the capabilities of a process, bound to its pid, its address
space, a nonce drawn for this boot and a revocation epoch, and sealed with a
64-byte MAC made of two keyed BLAKE3 hashes that only the kernel can make. Every
system call the kernel knows resolves the token of the caller first, and a bad MAC, a
broken binding, a revoked token or a missing capability is refused with EPERM.
Explained in [Capabilities](../kernel/capabilities-the-token.md#the-token).
Code: [`src/capabilities/token/types/defs.rs:23`](../../src/capabilities/token/types/defs.rs#L23 "CapabilityToken"),
[`src/syscall/contract/resolver/resolve.rs:34`](../../src/syscall/contract/resolver/resolve.rs#L34 "resolve").

## Capability word

The 64-bit mask of capability bits a process holds. At spawn it is the
required bits of the manifest plus the optional bits the spawn site grants, with
Network removed on a boot profile without network; a Linux guest gets 0.
Explained in [Manifests and
capabilities](../userland/manifests-and-capabilities-how-the-word.md#how-the-word-is-fixed).
Code: [`src/security/capsule_manifest/verify/caps_bits.rs:45`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps").

## Capsule

A signed ring 3 program, the form in which NONOS runs its own software outside
the kernel; a Linux guest is not a capsule. It ships as four files, declared
once in a `Capsule.mk`: its ELF, its NONOS ID certificate, its signed manifest
and its attestation trailer. The kernel starts it as its own process only after
the spawn gate verifies all four, with its own address space, its `proc.<pid>`
and `stdin.<pid>` inboxes, and the capability word its manifest and its spawn
site allow. Explained in [Userland](../userland/README.md#what-a-capsule-is).
Code: [`nonos-mk/capsule.mk:27`](../../nonos-mk/capsule.mk#L27 "CAPSULE_SLUG"),
[`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:27`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L27 "spawn_verified").
