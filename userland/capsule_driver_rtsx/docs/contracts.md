# capsule_driver_rtsx: contracts, wire and authority

What the driver needs from the kernel, what it serves and how, the authority it holds and what it keeps.

## Microkernel contract

A userland capsule. It reaches hardware only through the broker calls in
the diagram. It binds no interrupt (no MkIrqBind) and holds no port I/O.
It unmaps nothing itself: MkDeviceRelease clears Bus Master, then tears
down the register map and drains the DMA grants.

## Interface contract

Service `driver.rtsx0` on port 4290; the client of the kernel takes replies at
`endpoint.4294967380` (port 4291), a capsule caller by MkIpcReply.
`nonos_blk_client` names it `Driver::Rtsx`. Requests reach the medium only
from the kernel block layer (pid 0) and a StoreWrite holder, the
installer (`serve/admits.rs`, C6), as the SATA, NVMe and virtio-blk
drivers rule; a health check stays open.

## Wire format

Header: magic "NSDR" (0x4E534452), version 1, op, flags, a reserved half
word, request id, payload length; 20 bytes, little endian. A reply echoes
it, then an i32 status, then the payload. Ops: 1 HEALTHCHECK, 2 CAPACITY
(u64 blocks), 3 READ and 4 WRITE (lba u64, count u32 of 1..=128 blocks,
then the blocks for a write), 5 FLUSH (answers once the card has
programmed everything), 6 IDENTIFY (76 bytes in the layout of the SATA driver:
blocks, 512, model and serial lengths, medium 2 for SD, the CID product
name, its serial as 8 hex digits). Statuses: 0; -5 I/O; -6 past the end;
-13 sender refused; -19 service ended, another card; -22 bad op or count;
-30 write-protect switch; -90 bad length; -110 timed out; -123 no card.
Below it, command buffer, HAIMR, HCBCTLR, HDBCTLR and scatter-gather words
exactly as rtsx_pcr.c builds them (`src/wire`).

## Authority

`CAPSULE_REQUIRED_CAPS` = 0xB8018: IPC, Memory, Driver, DeviceEnum, Mmio,
Dma. No Irq. `CAPSULE_OPTIONAL_CAPS` = 0x100 (Debug), for the "rtsx:" lines.

## Privacy and persistence

It keeps nothing. The data of each request passes through the DMA buffer and
the IPC buffers and is wiped once answered (C8). The card is named in the
log by its size alone; its CID never reaches a log line or a Debug print,
and its serial goes only to the IDENTIFY of a StoreWrite holder, for the
the erase confirmation of installer (C5).
