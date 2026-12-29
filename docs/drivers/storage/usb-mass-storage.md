# USB mass storage

How NONOS reads and writes USB sticks and USB disks through `driver.usb_msc0`, and what it does not support.

## What it binds

`driver.usb_msc0` binds a USB interface of class 08h (mass storage), subclass 06h (SCSI transparent) and protocol 50h, the Bulk-Only Transport, with one bulk IN and one bulk OUT endpoint ([`userland/capsule_driver_usb_msc/src/descriptors/visitor.rs:50-59`](../../../userland/capsule_driver_usb_msc/src/descriptors/visitor.rs#L50-L59 "PROTOCOL_BULK_ONLY"), `PROTOCOL_BULK_ONLY`). USB Attached SCSI (UAS), protocol 62h, is tried first: a device whose configuration offers a UAS alternate with all four of its pipes is bound by UAS at high speed, and at SuperSpeed on streams when every data and status pipe takes them ([`userland/capsule_driver_usb_msc/src/scan/configure.rs:38-41`](../../../userland/capsule_driver_usb_msc/src/scan/configure.rs#L38-L41 "uas"), `uas`; [`userland/capsule_driver_usb_msc/src/scan/uas_bind.rs:39-58`](../../../userland/capsule_driver_usb_msc/src/scan/uas_bind.rs#L39-L58 "stream_log2"), `stream_log2`). A device with no UAS alternate, one at full or low speed, and one at SuperSpeed whose pipes take no streams are bound by Bulk-Only instead, so a device that offers only UAS is not served in those cases. The driver reads the SuperSpeed endpoint companion, so the burst size of a USB 3 device reaches the controller ([`userland/capsule_driver_usb_msc/src/descriptors/visitor.rs:75-97`](../../../userland/capsule_driver_usb_msc/src/descriptors/visitor.rs#L75-L97 "visit_companion"), `visit_companion`).

## Where it sits

The driver is a class [capsule](../../overview/glossary-boot-root-record.md#capsule) with no hardware [capability](../../overview/glossary-boot-root-record.md#capability): it holds CoreExec, IPC and Memory, the word 0x19 ([`userland/capsule_driver_usb_msc/Capsule.mk:18-25`](../../../userland/capsule_driver_usb_msc/Capsule.mk#L18-L25 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). Every transfer goes through the xHCI driver `driver.xhci0`, which the kernel lets only this driver and `driver.usb_hid0` reach ([`src/services/registry/held_table.rs:30-32`](../../../src/services/registry/held_table.rs#L30-L32 "HELD"), `driver.xhci0`).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant K as kernel block layer
    participant M as driver.usb_msc0
    participant X as driver.xhci0
    participant D as USB stick
    K->>M: OP_BLK_READ in 512-byte sectors
    M->>X: OP_BULK_OUT with the CBW
    X->>D: bulk OUT
    M->>X: OP_BULK_IN for the data
    M->>X: OP_BULK_IN for the CSW
    M->>K: status and sectors
```

The kernel block layer sends `OP_BLK_READ`, `OP_BLK_WRITE` or `OP_BLK_FLUSH` in 512-byte sectors ([`userland/capsule_driver_usb_msc/src/protocol/ops.rs:37`](../../../userland/capsule_driver_usb_msc/src/protocol/ops.rs#L37 "OP_BLK_FLUSH"), `OP_BLK_READ`). A read, or a write that covers whole device blocks, becomes one SCSI command; a write that covers part of a block becomes a read and a write. Each command goes out in a Command Block Wrapper (CBW) with `OP_BULK_OUT`, its data moves in pieces of at most 4096 bytes, and the answer comes back in a Command Status Wrapper (CSW) read with `OP_BULK_IN` ([`userland/capsule_driver_usb_msc/src/xhci/wire.rs:41-50`](../../../userland/capsule_driver_usb_msc/src/xhci/wire.rs#L41-L50 "OP_BULK_IN"), `data_phase`; [`userland/capsule_driver_xhci/src/protocol/limits.rs:55-56`](../../../userland/capsule_driver_xhci/src/protocol/limits.rs#L55-L56 "BULK_MAX"), `BULK_MAX`).

## Finding the device

The kernel starts this driver on any machine with an xHCI controller, since a stick is known only after USB enumeration. The driver then ([`userland/capsule_driver_usb_msc/src/scan/searching.rs:32-38`](../../../userland/capsule_driver_usb_msc/src/scan/searching.rs#L32-L38 "WINDOW_MS"), `WINDOW_MS`):

- waits up to 30 s for `driver.xhci0` to register;
- looks for a device for 10 s after that, and gives the ports 1.5 s to report their devices;
- once that window closes, looks at the ports again every 5 s, so a stick plugged in late is still taken.

Each root port gets three tries ([`userland/capsule_driver_usb_msc/src/scan/ports.rs:28-29`](../../../userland/capsule_driver_usb_msc/src/scan/ports.rs#L28-L29 "TRIES"), `TRIES`). A device of another class is left to its own driver. The first device that binds is served for the rest of the boot, and the driver does not look for a second one ([`userland/capsule_driver_usb_msc/src/scan/ports.rs:28-52`](../../../userland/capsule_driver_usb_msc/src/scan/ports.rs#L28-L52 "TRIES"), `Medium::Absent`).

The driver looks at the root ports of the xHCI controllers only. A stick behind a USB hub is not found in this release ([`userland/capsule_driver_usb_msc/src/xhci/port.rs:37-41`](../../../userland/capsule_driver_usb_msc/src/xhci/port.rs#L37-L41 "connected_ports"), `connected_ports`); see [USB hubs](../usb/hubs.md).

## Bringing a device up

Bring-up asks each logical unit in turn, one command at a time, so the server answers requests in the pauses ([`userland/capsule_driver_usb_msc/src/scan/command.rs:31-59`](../../../userland/capsule_driver_usb_msc/src/scan/command.rs#L31-L59 "Asking"), `command`):

- INQUIRY until one is answered, then TEST UNIT READY until the medium is ready, then READ CAPACITY;
- a unit that says NOT READY is sent one START UNIT ([`userland/capsule_driver_usb_msc/src/disk/ready.rs:53-71`](../../../userland/capsule_driver_usb_msc/src/disk/ready.rs#L53-L71 "test_ready"), `test_ready`);
- an answer of not yet is asked again after 50 ms, and three transport failures in a row, on any unit, give the device up ([`userland/capsule_driver_usb_msc/src/scan/pace.rs:31-50`](../../../userland/capsule_driver_usb_msc/src/scan/pace.rs#L31-L50 "LOST_TRIES"), `again`);
- the device has 30 s for all its units together, which gives a USB-SATA bridge or a slow stick time to come ready ([`userland/capsule_driver_usb_msc/src/scan/asking.rs:27`](../../../userland/capsule_driver_usb_msc/src/scan/asking.rs#L27 "DEVICE_MS"), `DEVICE_MS`);
- a unit with no medium is passed for the next unit once a second has gone by since configuration, and after the last unit the device is given up ([`userland/capsule_driver_usb_msc/src/scan/units.rs:35-44`](../../../userland/capsule_driver_usb_msc/src/scan/units.rs#L35-L44 "no_medium"), `no_medium`).

It reads the size with READ CAPACITY(10), and asks READ CAPACITY(16) of a device whose READ CAPACITY(10) last LBA is 0xFFFFFFFF ([`userland/capsule_driver_usb_msc/src/disk/capacity.rs:38-55`](../../../userland/capsule_driver_usb_msc/src/disk/capacity.rs#L38-L55 "capacity"), `capacity`).

## Reads, writes and flush

- Reads and writes use READ(10) and WRITE(10), or READ(16) and WRITE(16) when a request passes the 32-bit LBA or the 16-bit block count ([`userland/capsule_driver_usb_msc/src/span/mod.rs:75-77`](../../../userland/capsule_driver_usb_msc/src/span/mod.rs#L75-L77 "needs_cdb16"), `needs_cdb16`).
- The kernel asks in 512-byte sectors, at most 64 per request ([`userland/capsule_driver_usb_msc/src/protocol/limits.rs:26-29`](../../../userland/capsule_driver_usb_msc/src/protocol/limits.rs#L26-L29 "BLK_MAX_SECTORS"), `BLK_MAX_SECTORS`).
- Device blocks of 1024, 2048 or 4096 bytes are mapped onto those sectors: a request that starts or ends inside a block reads it whole, and a write changes it and writes it back ([`userland/capsule_driver_usb_msc/src/span/mod.rs:29-46`](../../../userland/capsule_driver_usb_msc/src/span/mod.rs#L29-L46 "sectors_per_block"), `sectors_per_block`). A GPT a tool laid in those blocks, as firmware reads a stick of them, is read in them and told in sectors ([`src/hardware/block_device/gpt/read.rs:96-110`](../../../src/hardware/block_device/gpt/read.rs#L96-L110 "laid_in_blocks"), `laid_in_blocks`; [`src/hardware/block_device/gpt/blocks.rs:99-130`](../../../src/hardware/block_device/gpt/blocks.rs#L99-L130 "in_sectors"), `in_sectors`). Firmware counts the partition of the loader in those blocks too, so its record is told in sectors before the table is asked for it ([`src/hardware/block_device/gpt/blocks.rs:83-85`](../../../src/hardware/block_device/gpt/blocks.rs#L83-L85 "record_in_sectors"), `record_in_sectors`; [`src/hardware/block_device/gpt/read.rs:132-135`](../../../src/hardware/block_device/gpt/read.rs#L132-L135 "record_in_sectors"), `in_blocks`), and the partition of the loader is found on it. The kernel passes over a stick whose capacity reply names a block length other than 512 bytes, and logs that length ([`src/hardware/block_device/rows/usb_msc_fit.rs:21-32`](../../../src/hardware/block_device/rows/usb_msc_fit.rs#L21-L32 "sectors_fit"), `sectors_fit`).
- A flush is SYNCHRONIZE CACHE(10). A device that answers ILLEGAL REQUEST has no cache to flush, and that counts as done ([`userland/capsule_driver_usb_msc/src/disk/capacity.rs:60-68`](../../../userland/capsule_driver_usb_msc/src/disk/capacity.rs#L60-L68 "sync_cache"), `sync_cache`).

Two habits of real devices that the Bulk-Only specification does not allow are accepted: a zero-length packet before the CSW, and a CSW sent in place of a data phase the device skipped. A transport that loses its phase is reset with Bulk-Only reset recovery ([`userland/capsule_driver_usb_msc/src/disk/recover.rs:45-55`](../../../userland/capsule_driver_usb_msc/src/disk/recover.rs#L45-L55 "reset_recovery"), `reset_recovery`).

## Access

The driver serves service [endpoint](../../overview/glossary-dma-pool.md#endpoint) 4224 ([`userland/capsule_driver_usb_msc/Capsule.mk:13`](../../../userland/capsule_driver_usb_msc/Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`), a [held endpoint](../../overview/glossary-hardware-broker.md#held-endpoint) that no capsule may send to ([`src/services/registry/held_table.rs:32`](../../../src/services/registry/held_table.rs#L32 "HELD"), `driver.usb_msc0`). The driver makes the same check itself: its block surface answers the client of the kernel alone, which arrives as sender pid 0. Every other sender gets `E_ACCES`, so the medium is written only through the kernel block layer ([`userland/capsule_driver_usb_msc/src/protocol/errno.rs:20-32`](../../../userland/capsule_driver_usb_msc/src/protocol/errno.rs#L20-L32 "E_ACCES"), `E_ACCES`). The installer therefore cannot install to a USB disk: its block client knows only the NVMe, SATA and virtio-blk drivers; see [Storage drivers](README.md#the-disk-list-of-the-installer).

When a stick carries NONOS, the block layer asks it before any internal disk, so a live boot keeps its state on the stick; see [Storage drivers](README-disks.md#how-a-disk-becomes-the-nonos-disk).

Files does not open a stick on this build. The drive service that reads one for Files is given no right to it, so each of its stick calls answers that it has none ([`userland/capsule_drives/src/kernel_stick.rs:34-35`](../../../userland/capsule_drives/src/kernel_stick.rs#L34-L35 "NoRight"), `NoRight`), and Files says `USB drives can't be opened on this build yet` ([`userland/nonos_drives/src/words.rs:32`](../../../userland/nonos_drives/src/words.rs#L32 "NOT_OPENABLE"), `NOT_OPENABLE`). A device that is not a stick shows no message in Files either: only the `[USB-MSC]` line below names it.

The driver holds no Debug capability and writes nothing to the [serial console](../../overview/glossary-rollback-index.md#serial-console) ([`src/userspace/capsule_driver_usb_msc/spawn.rs:54-56`](../../../src/userspace/capsule_driver_usb_msc/spawn.rs#L54-L56 "requested_caps"), `requested_caps`). The kernel says where the search of the driver stands instead, in one `[USB-MSC]` line read from the state reply of the driver ([`src/hardware/usb_msc_capsule/report.rs:49-51`](../../../src/hardware/usb_msc_capsule/report.rs#L49-L51 "report_line"), `report_line`).

## How it was verified

- `userland/usb_msc_proofs` is the [proof crate](../../overview/glossary-peer-list.md#proof-crate). It runs the descriptor walk, the BOT and SCSI codecs, the sector spans and the transport against a scripted device behind `driver.xhci0`. Its 136 tests and its clippy step, run with warnings as errors, passed on 2026-12-21.
- The boot matrix, `make nonos-mk-boot-matrix`, has two cells with the NONOS store on a USB stick on a `qemu-xhci` controller, one of 512-byte and one of 4096-byte blocks ([`scripts/bootmatrix/cells.py:48-49`](../../../scripts/bootmatrix/cells.py#L48-L49 "usb_block"), `usb_block`; [`scripts/bootmatrix/usb.py:89-97`](../../../scripts/bootmatrix/usb.py#L89-L97 "usb_stick"), `usb_stick`). No run of the matrix is reported for this commit.
- `tools/nonos_qemu` plugs the sealed stick into the xHCI controller as a `usb-storage` device ([`tools/nonos_qemu/machine.py:119-127`](../../../tools/nonos_qemu/machine.py#L119-L127 "usb_stick"), `usb_stick`). From a checkout with a sealed image:

```
nix run .#qemu -- --stick --usb
```

Not tested in this release.

USB sticks and USB disks have not been tested on hardware in this release.

## See also

- [Storage drivers](README.md)
- [USB and the xHCI host controller](../usb/README.md)
- [USB hubs](../usb/hubs.md)
- [SD cards and eMMC](sd-and-emmc.md)
- [Write a USB stick](../../install/usb-stick.md)
