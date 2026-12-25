# Glossary: STARK proof

Part of [Glossary](glossary.md).

## STARK proof

A proof, checked by the `nox_verify` verifier from the STARKs repository the
flake pins, that a measurement and its context fill a slot of an enrolled tree.
Every attestation trailer carries one beside its Merkle path, except a
development image, and a gate admits only when both the path and the proof
pass. Explained in [STARK
attestation](../security/stark-attestation.md#the-statement). Code:
[`src/security/capsule_attest/path.rs:72`](../../src/security/capsule_attest/path.rs#L72 "MAGIC_V5").

## Syscall tag

Four ASCII letters packed little-endian into the 64-bit system call number by
`tag4`, first letter in the lowest byte. `MkIpcSend` is `MISD` ([defs.rs:28](../../src/syscall/numbers/defs.rs#L28 "MkIpcSend")), so its number is
0x4453494D. Explained in [Syscalls](../abi/syscalls-numbers.md#numbers). Code:
[`src/syscall/abi/tag.rs:23`](../../src/syscall/abi/tag.rs#L23 "tag4").

## TLB shootdown

The round in which a CPU that changed a page table makes every other CPU that
may cache the old translation drop it and answer. A round still unanswered after
50 ms is sent again as an NMI, and after 2000 ms the machine stops
([request.rs:32](../../src/memory/paging/manager/shootdown/request.rs#L32-L35 "SHOOTDOWN_TIMEOUT_MS")). Explained in
[Scheduler and
SMP](../kernel/scheduler-and-smp-scheduling.md#shootdowns-and-stopping-the-other-cpus).
Code: [`src/memory/paging/manager/shootdown/request.rs:32`](../../src/memory/paging/manager/shootdown/request.rs#L32 "SHOOTDOWN_TIMEOUT_MS"),
[`src/memory/paging/manager/shootdown/slow.rs:27`](../../src/memory/paging/manager/shootdown/slow.rs#L27 "warn_slow").

## Toolkit

`nonos_toolkit`, the library every app links to draw with: theme and roles,
sizes and the display scale, widgets, icons, TrueType text and the paint layer.
The same crate also builds the toolkit service, which only answers a health
check and an animation tick; a kernel built with `nonos-capsule-toolkit`, as
the desktop features are, starts it at boot
([desktop_services.rs:108](../../src/userspace/init/spawn_plan/desktop_services.rs#L108-L111 "nonos-capsule-toolkit")). Explained in
[Design system](../userland/design-system/README.md). Code:
[`userland/toolkit/src/lib.rs:21`](../../userland/toolkit/src/lib.rs#L21 "animation").

## Tor network

The Tor onion network, route value `TOR` (stored as 1) and labelled `Tor`,
reached through `net.anon`, whose circuits always have three relays
([limits.rs:65](../../userland/capsule_net_anon/src/protocol/limits.rs#L65 "HOPS")). It trusts
the nine Tor directory authorities ([list.rs:40](../../userland/capsule_net_anon/src/directory/authority/list.rs#L40 "AUTHORITIES")) and reaches onion services at `.onion`
addresses. Qwen model downloads and Linux package installs take it whatever the
default network is, with two exceptions: `qwen get --direct`, or `d` in the
Marketplace, sends one model download directly, and a package mirror at a
private address is dialled directly. Explained in [Privacy
networks](../using/privacy-network.md). Code:
[`userland/nonos_route_link/src/chosen.rs:30`](../../userland/nonos_route_link/src/chosen.rs#L30 "chosen"),
[`userland/capsule_net_anon/src/protocol/limits.rs:65`](../../userland/capsule_net_anon/src/protocol/limits.rs#L65 "HOPS"),
[`userland/capsule_net_anon/src/directory/authority/list.rs:40`](../../userland/capsule_net_anon/src/directory/authority/list.rs#L40 "AUTHORITIES"),
[`userland/capsule_model_fetch/src/get/offer.rs:42`](../../userland/capsule_model_fetch/src/get/offer.rs#L42 "route_for").

## TPM

The TPM 2.0 chip. NONOS keeps its rollback floor there, derives machine keys and
the device secret from it without storing them, and reads PCR 4 from it to check
the loader. Hardened and Air-Gapped boots refuse to start without one
([mode.rs:57](../../nonos-bootloader/src/menu/types/mode.rs#L57 "requires_tpm")), and a
data volume keyed by the TPM stays closed without it. Explained in [Measured
boot and the TPM](../security/measured-boot-and-tpm.md). Code:
[`src/security/tpm/mod.rs:24`](../../src/security/tpm/mod.rs#L24 "boot_reads"), [`nonos-bootloader/src/menu/types/mode.rs:20`](../../nonos-bootloader/src/menu/types/mode.rs#L20 "SecurityMode").

## Trust anchor

The hybrid key pair, one Ed25519 and one ML-DSA-65 key, that signs every NONOS
ID certificate. The kernel compiles in the trust-anchor policy built from its
public halves, and a tree without that policy file does not build. Explained in
[Signing and publisher
keys](../userland/signing-and-publisher-keys.md#the-keys). Code:
[`src/security/nonos_trust_anchor/baked.rs:25`](../../src/security/nonos_trust_anchor/baked.rs#L25 "BAKED_TRUST_ANCHOR_POLICY").

## Trust set

The public files the seal writes under `nonos-data/trust`: each capsule NONOS
ID certificate, signed manifest and STARK trailer, the attestation roots and
policies, and the kernel public keys. The kernel embeds the capsule files and
the loader compiles in the keys of the kernel; for a tree that lacks the
files of a capsule, the flake builds no kernel and writes a note naming the capsule
([`tools/nix/image.nix:179`](../../tools/nix/image.nix#L179 "unsealed")).
Explained in [Build](../build/README.md). Code: [`tools/nix/image.nix:187`](../../tools/nix/image.nix#L187 "pieceSources"),
[`tools/nix/artifacts.nix:1`](../../tools/nix/artifacts.nix#L1 "artifacts").

## Widget

A piece of interface from `nonos_toolkit::widgets`, such as a `Button`, `Row` or
`Table`: built with `new` and builder methods, given its `State` by the app,
drawn into a rect with `draw`, and asked what a point hits with `hit`, which
uses the same geometry as `draw`. A widget keeps no state of its own and takes
every colour from the roles. Explained in
[Widgets](../userland/design-system/widgets.md). Code:
[`userland/toolkit/src/widgets/mod.rs:22`](../../userland/toolkit/src/widgets/mod.rs#L22 "button").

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
Code: [`src/security/zerostate/terminate.rs:56`](../../src/security/zerostate/terminate.rs#L56 "terminate"),
[`src/security/hardening/memory_sanitization/shutdown_wipe.rs:31`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L31 "zerostate_shutdown_wipe").
