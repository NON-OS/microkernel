# Glossary: Claim epoch

Part of [Glossary](glossary.md).

## Claim epoch

The number `MkDeviceClaim` returns, taken from one counter that starts at 1 and
grows with every claim. The calls that map MMIO, bind an interrupt, take a DMA
buffer or a port grant, or read or write PCI configuration on that device must
pass it back, and a call with an old one fails with ESTALE, -116 ([`src/syscall/microkernel/errnos.rs:60`](../../src/syscall/microkernel/errnos.rs#L60 "ERRNO_STALE")). Explained in
[Broker ABI](../abi/broker.md). Code: [`src/hardware/broker/claim/state.rs:34`](../../src/hardware/broker/claim/state.rs#L34 "EPOCH").

## Correlation token

The nonzero number the kernel gives each `MkIpcCall` from a counter. Only a
reply that carries the same number is delivered to the caller; a plain send
carries 0, so it cannot pass as a reply. Explained in
[IPC](../kernel/ipc.md#blocking-waking-and-timeouts). Code:
[`src/syscall/microkernel/ipc/call/sys_ipc_call.rs:49`](../../src/syscall/microkernel/ipc/call/sys_ipc_call.rs#L49 "next_call_token").

## Data volume

The encrypted volume the disk plan places at sector 262,144 or above, which
holds imported files such as the Qwen models; each 512-byte sector is sealed on
its own with ChaCha20-Poly1305. On an installed disk its key is derived from the
TPM under the label `blockfs.data.v1`; the kernel can also key it with a
passphrase, but no capsule asks for that in this release ([key_pick.rs:33](../../src/fs/blockfs_volume/key_pick.rs#L33 "blockfs.data.v1")). On a live stick the
volume is held in RAM under a key drawn for that boot and is gone at power off.
Explained in [Device secrets and
keys](../security/device-secrets-and-keys-storage.md#the-data-volume). Code:
[`src/fs/blockfs_volume/open_machine.rs:36`](../../src/fs/blockfs_volume/open_machine.rs#L36 "open_machine_volume"), [`src/fs/blockfs_volume/session.rs:40`](../../src/fs/blockfs_volume/session.rs#L40 "open_session_volume").

## Development image

A profile development twin, `<profile>-dev`: the same kernel features,
path-only attestation and the `dev-qemu` loader policy, sealed with throwaway
keys by `make dev-image` in a copy of the checkout under `target/dev/tree`. Its
gates take a capsule on its Merkle path without the STARK proof, and the seal
refuses it for a release. Explained in [The
seal](../build/seal.md#without-the-release-keys). Code: [`tools/nonos-dev-image:45`](../../tools/nonos-dev-image#L45 "main").

## Device pixel ratio

How many screen pixels the Browser draws per CSS pixel: the display scale, read
in quarters. A page is laid out in CSS pixels against the pane divided by it,
then carried into screen pixels in one pass, so it keeps the size its author
meant; media queries on `resolution` answer it, and scripts see CSS pixels.
Explained in [Display
scale](../userland/design-system/scaling.md#in-a-web-page). Code:
[`userland/capsule_browser/src/browser/layout/boxmodel/post/device.rs:29`](../../userland/capsule_browser/src/browser/layout/boxmodel/post/device.rs#L29 "doc_to_device").

## Device secret

Four field words the TPM derives as the witness of the anonymous device proof,
under a policy the release approves over PCR 9 and this machine PCRs 0, 4 and
7. It is never stored; a firmware or loader change gives a new one, while a
kernel update the release approved keeps it. In this release only `app.prove`
holds the `DeviceSecret` capability that receives it. Explained in [Device
secrets and keys](../security/device-secrets-and-keys-sealing.md#the-device-secret).
Code: [`src/security/tpm/device_secret/mod.rs:52`](../../src/security/tpm/device_secret/mod.rs#L52 "device_secret").

## Directmap

The kernel linear, never executable mapping of the first 256 GiB of physical
memory at 0xFFFF_8000_0000_0000, PML4 slot 256. The bootloader builds it, and
the kernel reaches page tables, user frames and the handoff through it.
Explained in [Memory and paging](../kernel/memory-and-paging.md). Code:
[`src/memory/layout/constants/regions.rs:30`](../../src/memory/layout/constants/regions.rs#L30 "DIRECTMAP_BASE").

## Disk plan

One plain sector at LBA 245,760, with the magic `NONOSDP1`, that names the data
volume range and up to 30 files to import ([plan_types.rs:44](../../src/fs/blockfs_volume/plan_types.rs#L44 "MAX_IMPORTS")). The kernel checks every range in it
against the disk and against each other before it uses any; a live stick plan
names no volume. Explained in [Storage
drivers](../drivers/storage/README-disks.md#the-disk-layout). Code:
[`src/fs/blockfs_volume/plan_types.rs:37`](../../src/fs/blockfs_volume/plan_types.rs#L37 "PLAN_LBA").

## Display scale

How many screen pixels an app draws per logical pixel, counted in quarters: 4 is
1x, 6 is 1.5x, 8 is 2x. The app skeleton sets it once per process from the
short side of the display, and every widget converts its logical sizes through
`scale().px`, so an app comes out the same size to the eye on any panel.
Explained in [Display scale](../userland/design-system/scaling.md). Code:
[`userland/toolkit/src/design/scale.rs:43`](../../userland/toolkit/src/design/scale.rs#L43 "px"),
[`userland/capsule_install/brand/src/scale_rule.rs:23`](../../userland/capsule_install/brand/src/scale_rule.rs#L23 "quarters_for").
