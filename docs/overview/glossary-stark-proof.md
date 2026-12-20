# Glossary: STARK proof

Part of [Glossary](glossary.md).

## STARK proof

A proof, checked by the `nox_verify` verifier from the STARKs repository the
flake pins, that a measurement and its context fill a slot of an enrolled tree.
Every attestation trailer carries one beside its Merkle path, except a
development image, and a gate admits only when both the path and the proof
pass. Explained in [STARK
attestation](../security/stark-attestation.md#the-statement). Code:
`src/security/capsule_attest/path.rs`.

## Syscall tag

Four ASCII letters packed little-endian into the 64-bit system call number by
`tag4`, first letter in the lowest byte. `MkIpcSend` is `MISD`, so its number is
0x4453494D. Explained in [Syscalls](../abi/syscalls-numbers.md#numbers). Code:
`src/syscall/abi/tag.rs`.

## TLB shootdown

The round in which a CPU that changed a page table makes every other CPU that
may cache the old translation drop it and answer. A round still unanswered after
50 ms is sent again as an NMI, and after 2000 ms the machine stops. Explained in
[Scheduler and
SMP](../kernel/scheduler-and-smp-scheduling.md#shootdowns-and-stopping-the-other-cpus).
Code: `src/memory/paging/manager/shootdown/request.rs`,
`src/memory/paging/manager/shootdown/slow.rs`.

## Toolkit

`nonos_toolkit`, the library every app links to draw with: theme and roles,
sizes and the display scale, widgets, icons, TrueType text and the paint layer.
The same crate also builds the toolkit service, which only answers a health
check and an animation tick, and is no longer started at boot. Explained in
[Design system](../userland/design-system/README.md). Code:
`userland/toolkit/src/lib.rs`.

## Tor network

The Tor onion network, route value `TOR` (stored as 1) and labelled `Tor`,
reached through `net.anon`, whose circuits always have three relays. It trusts
The Tor nine directory authorities and reaches onion services at `.onion`
addresses. Qwen model downloads and Linux package installs take it whatever the
default network is, with two exceptions: `qwen get --direct`, or `d` in the
Marketplace, sends one model download directly, and a package mirror at a
private address is dialled directly. Explained in [Privacy
networks](../using/privacy-network.md). Code:
`userland/nonos_route_link/src/chosen.rs`,
`userland/capsule_net_anon/src/protocol/limits.rs`,
`userland/capsule_net_anon/src/directory/authority/list.rs`,
`userland/capsule_model_fetch/src/get/offer.rs`.

## TPM

The TPM 2.0 chip. NONOS keeps its rollback floor there, derives machine keys and
the device secret from it without storing them, and reads PCR 4 from it to check
the loader. Hardened and Air-Gapped boots refuse to start without one, and a
data volume keyed by the TPM stays closed without it. Explained in [Measured
boot and the TPM](../security/measured-boot-and-tpm.md). Code:
`src/security/tpm/mod.rs`, `nonos-bootloader/src/menu/types/mode.rs`.

## Trust anchor

The hybrid key pair, one Ed25519 and one ML-DSA-65 key, that signs every NONOS
ID certificate. The kernel compiles in the trust-anchor policy built from its
public halves, and a tree without that policy file does not build. Explained in
[Signing and publisher
keys](../userland/signing-and-publisher-keys.md#the-keys). Code:
`src/security/nonos_trust_anchor/baked.rs`.

## Trust set

The public files the seal writes under `nonos-data/trust`: each capsule NONOS
ID certificate, signed manifest and STARK trailer, the attestation roots and
policies, and the kernel public keys. The kernel embeds the capsule files and
the loader compiles in the keys of the kernel; for a tree that lacks the
files of a capsule, the flake builds no kernel and writes a note naming the capsule.
Explained in [Build](../build/README.md). Code: `tools/nix/image.nix`,
`tools/nix/artifacts.nix`.

## Widget

A piece of interface from `nonos_toolkit::widgets`, such as a `Button`, `Row` or
`Table`: built with `new` and builder methods, given its `State` by the app,
drawn into a rect with `draw`, and asked what a point hits with `hit`, which
uses the same geometry as `draw`. A widget keeps no state of its own and takes
every colour from the roles. Explained in
[Widgets](../userland/design-system/widgets.md). Code:
`userland/toolkit/src/widgets/`.

## ZeroState

The wipe `terminate` runs before every shutdown and restart. It stops the other
CPUs and the claimed devices, wipes DMA buffers, process memory, kernel stacks,
file system caches, the key vault, the RAM log and the kernel heap, then hands
the machine to the firmware. A forced power-off or a power cut skips it, and a
kernel panic wipes only the kernel heap before it powers off. Apart from the RAM
log it does not reach kernel statics outside the heap, the data volume key among
them, or a live stick in-memory volume. The desktop Power Off and the
installers' restart run it, through the power capsule. Explained in [Device secrets and
keys](../security/device-secrets-and-keys-storage.md#wiped-at-shutdown-and-reboot).
Code: `src/security/zerostate/terminate.rs`,
`src/security/hardening/memory_sanitization/shutdown_wipe.rs`.
