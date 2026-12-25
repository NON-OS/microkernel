# Glossary: DMA pool

Part of [Glossary](glossary.md).

## DMA pool

Memory the hardware broker reserves for DMA buffers: a low pool below 4 GiB for
devices that can only name 32-bit addresses, and a high pool for display
surfaces. A run of pages goes back only to the pool it came from. Explained in
[The hardware broker](../kernel/hardware-broker.md#dma-buffers). Code:
[`src/hardware/broker/dma/pool/mod.rs:17`](../../src/hardware/broker/dma/pool/mod.rs#L17 "DMA").

## Driver capsule

A capsule, built from a `userland/capsule_driver_*` crate, that drives one kind
of device from ring 3. It reaches its device only through grants from the
hardware broker and serves it over IPC, to the kernel or to other capsules. The
tree has 67 driver crates on 2026-12-20; the default image carries 52, and the
[driver capsules](../drivers/driver-capsules.md) page names the rest. Explained in [Writing a
driver](../drivers/writing-a-driver.md). Code: [`mk/20-build.mk:786`](../../mk/20-build.mk#L786 "capsule_driver_virtio_rng"),
[`userland/capsule_driver_virtio_rng/Capsule.mk:6`](../../userland/capsule_driver_virtio_rng/Capsule.mk#L6 "CAPSULE_SLUG").

## Endpoint

A named IPC address with a port. A capsule manifest declares its service
endpoint, which others send to, and its reply endpoint; the kernel service
registry records each with the pid that serves it and the capability bits a
sender must hold. Explained in [IPC](../kernel/ipc.md#the-model). Code:
[`src/services/registry/endpoint.rs:22`](../../src/services/registry/endpoint.rs#L22 "ServiceEndpoint"),
[`src/security/capsule_manifest/schema/endpoint.rs:21`](../../src/security/capsule_manifest/schema/endpoint.rs#L21 "EndpointKind").

## Enrollment

Committing a set of measurements, such as the BLAKE3 hash of the
ELF of every capsule, to one Merkle policy tree, then writing its root and a trailer for each
member. The seal runs one enrollment for the capsule set and one each for the
kernel and the loader, and keeps the capsule enrollment already in the tree when
no capsule source changed. The pad seed is derived from the enroll key and the members
([derive.rs:119](../../nonos-stark-enroll/src/derive.rs#L119 "pad_seed")), so the same
members under the same key give the same root. Explained in [STARK
attestation](../security/stark-attestation-trailers.md#who-makes-the-trailers). Code:
[`nonos-stark-enroll/src/commands.rs:25`](../../nonos-stark-enroll/src/commands.rs#L25 "emit"), [`tools/nonos_seal/__main__.py:34`](../../tools/nonos_seal/__main__.py#L34 "main").

## ESP

The EFI system partition, a FAT volume. It holds the loader as
`EFI/BOOT/BOOTX64.EFI` and, under `EFI/nonos`, the signed `kernel.bin`, the
trailer of the loader, the boot-root record, the kernel approval when there is one,
and `boot.cfg`. Explained in [Install to
disk](../install/install-to-disk-written.md#what-is-written). Code:
[`tools/nonos_seal/esp.py:40`](../../tools/nonos_seal/esp.py#L40 "BOOTX64").

## File store

The `vfs_pool` service, `capsule_vfs`. It holds every file the desktop and its
apps see in its own memory, serves holders of FileSystem, and writes a file to
the package store only when asked to keep it on a boot that keeps data.
Explained in [Files](../using/files.md). Code:
[`userland/capsule_vfs/Capsule.mk:13`](../../userland/capsule_vfs/Capsule.mk#L13 "vfs_pool"),
[`userland/capsule_vfs/src/server/handlers/persist_gate.rs:32`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L32 "may_persist").

## Foreign process

<a id="guest"></a>A process that runs code the kernel has not verified, on x86_64 or aarch64; the Linux pages call it a guest. The Linux personality serves x86_64 Linux programs; its arm64 system-call table is not written yet. The Linux personality creates one with `MkForeignSpawn`, which needs ForeignExec ([mk_device.rs:75](../../src/syscall/contract/cap_table/mk_device.rs#L75-L90 "MkForeignSpawn")), and it starts with a capability word of 0 ([spawn_guest.rs:42](../../src/process/foreign/spawn_guest.rs#L42 "install_spawn")). A system call number the kernel does not know is parked for its supervising capsule to answer. Explained in [The Linux personality](../userland/linux-personality.md). Code: [`src/process/foreign/spawn.rs:27`](../../src/process/foreign/spawn.rs#L27 "sys_foreign_spawn"), [`src/process/foreign/trap.rs:28`](../../src/process/foreign/trap.rs#L28 "redirect").

## Grant

One revocable piece of a claimed device that the hardware broker hands the
claiming process: an MMIO window, a DMA buffer, an interrupt binding or, on
x86_64, a port range. Each has a grant id, and the broker revokes it on unmap,
on device release and when the process exits. Explained in [The hardware
broker](../kernel/hardware-broker.md#revocation). Code:
[`src/hardware/broker/grant/mod.rs:26`](../../src/hardware/broker/grant/mod.rs#L26 "drain_for_pid"), [`src/process/exit/devices.rs:46`](../../src/process/exit/devices.rs#L46 "release_all_for_pid").
