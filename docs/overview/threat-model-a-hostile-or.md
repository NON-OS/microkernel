# Threat model: A hostile or faulty device

Part of [Threat model](threat-model.md).

### A hostile or faulty device

On Intel VT-d machines the [IOMMU](glossary-hardware-broker.md#iommu) confines
device DMA. Every image turns translation on at boot, and a device the boot PCI
scan did not find, such as a card added later, is denied (`bring_up` in
[`src/arch/x86_64/iommu/unit/bringup/run.rs:41-51`](../../src/arch/x86_64/iommu/unit/bringup/run.rs#L41-L51 "bring_up")). When a driver claims a
device that a unit in service covers, the broker puts it in the [IOMMU
domain](glossary-hardware-broker.md#iommu-domain) of that driver capsule, so it
reaches only what that capsule was granted, and refuses a claim the unit cannot
confine or whose interrupts it cannot remap (`attach` in
`src/hardware/broker/confine/attach.rs`, `verdict` in
`src/hardware/broker/confine/decide.rs`). A claimed device starts with bus
mastering off until its driver turns it on, the boot PCI pass never turns it on
for a device, and a released device has its bus mastering turned off before it
leaves the domain (`release` in [`src/hardware/broker/claim/release.rs:50-62`](../../src/hardware/broker/claim/release.rs#L50-L62 "release")).
At shutdown and restart every claimed device is stopped and its DMA buffers
wiped before the rest of memory is (`quiesce_all_devices` in
`src/security/hardening/memory_sanitization/shutdown_wipe.rs:33-37`).

### An observer on the network

The browser, the Terminal and the wallet connect through the [Nym
mixnet](glossary-linux-personality.md#nym-mixnet) by default, and Direct is used only when the
person chose it in a build with the `direct-route` feature (`pick` in
[`userland/nonos_route_link/src/pick.rs:116-126`](../../userland/nonos_route_link/src/pick.rs#L116-L126 "pick")).
Downloads for an install go over
[Tor](glossary-stark-proof.md#tor-network) whatever the default (`install_route` in
[`userland/nonos_route_link/src/pick.rs:58-72`](../../userland/nonos_route_link/src/pick.rs#L58-L72 "install_route")), except a model the person asks
to download direct, with `qwen get --direct` or `d` on its Marketplace card
(`DIRECT_WORD` in [`userland/capsule_model_fetch/src/get/run.rs:40`](../../userland/capsule_model_fetch/src/get/run.rs#L40 "DIRECT_WORD")). The
chain reads of the wallet never go direct (`private_only` in
[`userland/nonos_route_link/src/pick.rs:84-98`](../../userland/nonos_route_link/src/pick.rs#L84-L98 "private_only")). No image this release builds
asks a time server: net.ntp, which would ask only under Direct, is not started
on any release image (`spawn_ntp` in
[`src/userspace/init/spawn_plan/network/mod.rs:31-32`](../../src/userspace/init/spawn_plan/network/mod.rs#L31-L32 "spawn_legacy_stack")). The network drivers this
release builds (e1000, rtl8139, rtl8169, virtio-net, iwlwifi and rtl8821ce) draw
a random, locally administered station address at bring-up instead of using the
factory one (`apply` in [`userland/nonos_mac/src/local.rs:53-62`](../../userland/nonos_mac/src/local.rs#L53-L62 "apply")). [How the Nym
and Tor transports are built](../security/anonymity-transports.md) says what
`net.nym` and `net.anon` implement of each protocol, and what they leave out.

### Someone who takes the machine while it is off

The data volume of a live boot was only in RAM, and it fades with the power: the wipe
before a restart does not reach it. On an installed disk the data volume holds
only sealed sectors. The package store beside it is not encrypted, so the files
kept there, the answers of setup among them, can be read from the disk, apart from
records their capsule sealed (`append` in
[`userland/capsule_vfs/src/blk/store_write.rs:39-84`](../../userland/capsule_vfs/src/blk/store_write.rs#L39-L84 "append")). The TPM derives the volume
key from a seed it never releases and the current boot [PCRs](glossary-linux-personality.md#pcr),
and stores nothing, so the same disk in another machine, or the same machine in
another boot state, gets a different key (`TPM2_HMAC` in
[`src/security/tpm/machine_key/mod.rs:19-33`](../../src/security/tpm/machine_key/mod.rs#L19-L33 "TPM2_HMAC")).
