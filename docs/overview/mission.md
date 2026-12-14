# Mission

What NONOS is for, who it serves, and what it does not try to be.

## What NONOS is

NONOS is a private operating system for running AI on hardware the person owns. Release images are built for x86_64 computers, and an aarch64 kernel, with a first stage for Apple silicon, runs as a preview under QEMU ([Architectures](../README-architectures.md)). Its kernel is a capability microkernel written in Rust, and it runs on every core: it starts every CPU the firmware enables and schedules processes on all of them. Most of what a person would call the operating system runs above it in ring 3, each part as a [capsule](glossary-boot-root-record.md#capsule): the drivers, the network stack, the desktop, the apps, and a [Linux personality](glossary-linux-personality.md#linux-personality) that runs Linux programs. Each capsule starts with the capabilities its signed [manifest](glossary-linux-personality.md#manifest) grants and nothing more, and the kernel checks them on every NONOS syscall. On Intel VT-d and AMD-Vi machines the [IOMMU](glossary-hardware-broker.md#iommu) confines device DMA and remaps interrupts: each PCI device a driver claims reaches only the buffers granted to that driver (`attach` in [`src/hardware/broker/confine/attach.rs:30-81`](../../src/hardware/broker/confine/attach.rs#L30-L81 "attach")). Every profile drives both, since `microkernel-core` carries `nonos-iommu-enforce`, `nonos-iommu-intremap` and `nonos-iommu-amdvi` (`Cargo.toml`). AMD-Vi has run only under the QEMU AMD IOMMU, where the boot reads `amd-vi present, enforcing=1` (`docs/hardware/evidence/2026-10-25/seeded-iommu/`), not yet on an AMD machine. [IOMMU](../kernel/iommu.md) says what is left open when no unit is in service. The kernel itself keeps memory, scheduling, IPC, capabilities and capsule spawn, and in this release also the [TPM](glossary-stark-proof.md#tpm) driver and the encrypted [data volume](glossary-claim-epoch.md#data-volume). [Architecture](architecture.md) shows how the parts fit together.

## What it is for

Each aim below is held by code you can read.

### A machine that forgets

Every boot is [amnesic](glossary-amnesic-boot.md#amnesic-boot): nothing is kept unless the person chooses to install, in first-boot setup or from the boot menu, and an image built with `install` set to false can never keep anything (`nonos.toml:22-25`). On a live stick the data volume lives in RAM, sealed under a key made for that boot alone, and is gone at power off (`src/fs/cryptoblock/ram.rs`). Before a shutdown or restart the kernel runs the [ZeroState](glossary-stark-proof.md#zerostate) wipe over device buffers, process memory, kernel stacks, caches, its key vault and its heap (`zerostate_shutdown_wipe` in [`src/security/hardening/memory_sanitization/shutdown_wipe.rs:30-80`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L30-L80 "zerostate_shutdown_wipe")). The wipe leaves kernel statics outside the heap, the data volume key in `VOLUME` among them ([`src/fs/blockfs_volume/state.rs:35-40`](../../src/fs/blockfs_volume/state.rs#L35-L40 "VOLUME")), and a live stick in-memory volume. The desktop runs it: Power Off in its menu and the Power key ask first, then the power capsule asks the kernel to shut down through the wipe (`requested` in `userland/capsule_power/src/off/mod.rs`), and the installers' restart goes through the same capsule (`op_allowed` in `userland/capsule_power/src/off/rule.rs`). A booted check found a secret in RAM before Power Off and none after it (`docs/security/privacy-evidence/2026-10-25/zs/`). A kernel panic wipes only the kernel heap before it powers off (`panic_wipe_and_off` in `src/security/zerostate/panic_wipe.rs`), and a power cut or a forced power-off wipes nothing. [Design principles](design-principles-amnesic-by-default.md#amnesic-by-default) gives the order of the wipe and the code for each step.

### Only checked code runs

Before a capsule runs, the kernel checks its certificate, then its manifest and image under a policy that requires both Ed25519 and ML-DSA-65 signatures (`NONOS_PRODUCTION_POLICY` in [`src/security/nonos_id_cert/policy.rs:28-29`](../../src/security/nonos_id_cert/policy.rs#L28-L29 "NONOS_PRODUCTION_POLICY")), then its [attestation](glossary-amnesic-boot.md#attestation). It installs only the capabilities the manifest grants. [Design principles](design-principles-everything-that-runs.md#everything-that-runs-is-signed-and-measured) walks through each step. Before any capsule, the loader of a release image refuses a kernel whose signature or STARK trailer fails, and the kernel checks the loader in turn before init (`check_bootloader` in [`src/security/boot/loader_check/run.rs:28-31`](../../src/security/boot/loader_check/run.rs#L28-L31 "check_bootloader")); [Boot chain and signatures](../security/boot-chain-and-signatures.md) says what each side checks and what rests on the verification code of the loader itself.

### Tor and Nym by default on the network

The browser, the Terminal and the wallet connect through the default network: the [Nym mixnet](glossary-linux-personality.md#nym-mixnet), unless the person picks [Tor](glossary-stark-proof.md#tor-network) or Direct (`NYM`, `TOR` and `DIRECT` in [`userland/policy_proto/src/route.rs:33-40`](../../userland/policy_proto/src/route.rs#L33-L40 "DIRECT")). The wallet never goes direct: under a Direct default it takes Nym, or Tor when Nym is not running (`private_only` in [`userland/nonos_route_link/src/pick.rs:92-99`](../../userland/nonos_route_link/src/pick.rs#L92-L99 "PRIVATE_DOWN")). When the chosen network is not running there is no route, and nothing falls back to a direct connection (`pick` in [`userland/nonos_route_link/src/pick.rs:83-97`](../../userland/nonos_route_link/src/pick.rs#L83-L97 "private_only")). Downloads for an install, a Qwen model or a Linux package, go over Tor whatever the default (`install_route` in [`userland/nonos_route_link/src/pick.rs:58-72`](../../userland/nonos_route_link/src/pick.rs#L58-L72 "install_route")). A model goes direct only when the person asks for that one download, with `qwen get --direct` in the Terminal or `d` on its Marketplace card (`DIRECT_WORD` in [`userland/capsule_model_fetch/src/get/run.rs:40`](../../userland/capsule_model_fetch/src/get/run.rs#L40 "DIRECT_WORD")), and the mirror then sees this machine address. See [Privacy network](../using/privacy-network.md).

### A local model and Linux programs

In the Terminal, `qwen get` downloads the files of a Qwen model tier, and the kernel keeps each file on the data volume only if its SHA-256 matches the pin in the signed model catalogue (`StreamImport` in [`src/capabilities/types/defs.rs:67-68`](../../src/capabilities/types/defs.rs#L67-L68 "StreamImport"), `userland/capsule_model_fetch/Capsule.mk`). The model runs under the Linux personality, and a Linux program that holds a model gets no internet socket (`refuse_inet` in [`userland/capsule_linux/src/linux/net/offline.rs:40-43`](../../userland/capsule_linux/src/linux/net/offline.rs#L40-L43 "refuse_inet")). The same personality runs other x86_64 Linux programs, each only if the proof kept beside it verifies. See [Local model](../using/local-ai.md) and [Linux programs](../using/linux-programs.md).

### A wallet that does not hold its key

The keyring capsule holds the wallet key and signs with it. The wallet keeps only a record sealed to this machine in its current boot state, and the keyring seals or opens that record only for a sender the service registry names as the wallet (`allowed` in [`userland/capsule_keyring/src/server/vault_gate/mod.rs:22-24`](../../userland/capsule_keyring/src/server/vault_gate/mod.rs#L22-L24 "allowed")). The raw key leaves the keyring only on an explicit export request from the process it belongs to (`wallet_export` in [`userland/capsule_keyring/src/server/handlers/wallet_export.rs:27-33`](../../userland/capsule_keyring/src/server/handlers/wallet_export.rs#L27-L33 "wallet_export")). See [Wallet](../using/wallet.md).

### Models and agents on the CPU

[Tide](../userland/tide/README.md) runs GGUF models on the CPU, streaming those larger than memory a layer at a time, and advances every waiting session on one shared read of the weights (`wave` in [`userland/tide_engine/src/tide/wave.rs:34`](../../userland/tide_engine/src/tide/wave.rs#L34 "wave")). Every CPU class gives the same bits, so each answer carries a receipt a second machine can replay. The [agent forge](../userland/agents/README.md) builds a project from tests the person approves once and seals: no task may write inside a sealed test (`write_allowed` in [`userland/agent_graph/src/rules/write.rs:50`](../../userland/agent_graph/src/rules/write.rs#L50 "write_allowed")), and a change merges only on green and a review.

### Build on NONOS, get paid in NOX

A person who builds an application, a skill pack or a model pack can list it on the Agora from a machine with a NOX bond. A buyer pays once in NOX, and the seller is credited the price less a fee of one tenth fixed in code, split between bonded machines for verified work, creators by verified install and the team (`parts` in [`nox/vyper/src/fee_split.vy:34-39`](../../nox/vyper/src/fee_split.vy#L34-L39 "parts")). No Agora contract is deployed: the contracts run on a fork of Ethereum mainnet until two independent audits ([NOX and the Agora](../roadmap/nox-agora.md), [OS features and their contracts](../nox/os-features.md)).

## Who it is for

- A person who wants a laptop that keeps nothing by default and sends the connections of the system itself through an anonymity network. Start with [Install](../install/README.md).
- A person who holds keys and wants every program on the machine to run with only the rights it was enrolled for. Read the [threat model](threat-model.md), then [Wallet](../using/wallet.md).
- An OS developer or a security reviewer who wants each claim tied to a file and a line. Read [Architecture](architecture.md) and [Design principles](design-principles.md).
- A contributor who wants to write an app or a driver. Read [Contributing](../contributing/README.md), then [Writing an app](../userland/writing-an-app.md) or [Writing a driver](../drivers/writing-a-driver.md).

## What NONOS is not

- Not a Linux distribution. There is no Linux kernel. Linux programs run in processes that hold no NONOS capabilities, and a call the personality does not serve gets ENOSYS (`unserved` in [`userland/capsule_linux/src/linux/serve/unserved.rs:23-43`](../../userland/capsule_linux/src/linux/serve/unserved.rs#L23-L43 "unserved")).
- Not broad hardware support yet. This release builds bootable images for x86_64 only. The aarch64 kernel builds as a preview that boots under QEMU and is not a release target (`nonos-arch-preview` in `Cargo.toml`). The riscv64 backend does not build into a kernel at all: it has no kernel target file, and its entry calls a `kernel_main` that does not exist (`src/arch/riscv64/boot/entry.rs`); see [Architectures](../architectures/README.md). A Standard or Hardened image carries 18 [driver capsules](glossary-dma-pool.md#driver-capsule) for a fixed list of device classes and chips, which the [support matrix](../hardware/MATRIX.md) gives; the Air-Gapped image drops the six network drivers, and the QEMU image carries 11 (`profiles` in [`tools/nix/config.nix:109-157`](../../tools/nix/config.nix#L109-L157 "profiles")).
- Not anonymous against every observer. Direct shows this machine address to every site it reaches. net.nym and net.anon start on every boot that starts the network stack, whatever the choice, and contact a gateway or build a circuit even when nothing uses them, so the local network can see that NONOS runs Nym and Tor. The [threat model](threat-model.md) lists the other limits.
- Not verified as a whole. [Proof crates](glossary-peer-list.md#proof-crate) test the shipped kernel and capsule source on the host, and Lean 4 models cover chosen properties. NONOS makes no claim of functional correctness for the whole kernel; [Design principles](design-principles-proofs-live-next.md#proofs-live-next-to-the-code) gives the results on this commit.
- Not independently audited. This release claims no third-party security audit.

## See also

- [Overview](README.md)
- [Architecture](architecture.md)
- [Threat model](threat-model.md)
- [FAQ](faq.md)
- [What is new in 0.9.4](../release/0.9.4-what-is-new/README.md)
- [Release notes for 0.9.3](../release/0.9.3.md)
- [Release notes for 0.9.2](../release/0.9.2.md)
