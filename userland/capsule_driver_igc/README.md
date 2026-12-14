# capsule_driver_igc

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/igc_capsule`)
embeds and spawns it under `nonos-capsule-driver-igc` (the
`microkernel-driver-igc` build), the broker scope row `driver.igc_0` admits
its id list, and net.core and net.l2 reach it through
`src/services/registry/nics.rs`. Its certificate, manifest and v5 path trailer are committed under `nonos-data/trust/capsules`.

## Role

`capsule_driver_igc` is the Intel I225 and I226 2.5 GbE Ethernet driver
capsule (Linux `igc`). It owns the PCI function, BAR0, one advanced RX
queue, one advanced TX queue and raw Ethernet frame movement, and stops at
the frame boundary. The chip list, Linux sources compared and what is
verified are in `docs/drivers/ethernet/intel-igc.md`.

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, as driver.e1000_0)
    v
driver.igc_0 -- broker MMIO + DMA rings --> I225 / I226 (internal PHY)
    |
    `-- polled: no interrupt is bound
```

## Microkernel contract

- `MkDeviceList` finds the first Intel Ethernet function whose ID is in
  the igc table (every `IGC_DEV_ID_*` in Linux igc_hw.h).
- `MkDeviceClaim` claims it; `MkPciConfigWrite` turns on Memory Space with
  Bus Master off, and turns Bus Master on only after the reset, once both
  rings name the memory of the driver and before either queue is enabled.
- `MkMmioMap` maps BAR0, which must reach `BAR0_MIN_BYTES` (64 KiB, the
  register file up to TXDCTL(0)) in the device record and as mapped;
  `MkDmaMap` takes the RX ring, RX buffers, TX ring and TX buffers.
- `MkDeviceRelease` gives the device back. It clears Bus Master and reads it
  back before it frees every grant, so the driver unmaps nothing by hand.
- `MkIpcRecv` and `MkIpcSend` serve `service:4272:driver.igc_0`.
- `CryptoRandom` draws the station address each boot.

No interrupt is bound and IMS is never written.

## Interface contract

Same operations as `driver.e1000_0`: `OP_HEALTHCHECK`, `OP_LINK_STATUS`
(1 byte), `OP_MAC_ADDRESS` (6 bytes), `OP_TX_PACKET`, `OP_RX_PACKET`
(length and frame), `OP_RX_BATCH` (every waiting frame, numbered, kept
until the next number), `OP_STATS` (48-byte snapshot).

## Authority

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, Driver, DeviceEnum,
Mmio, Dma. No Crypto: `CryptoRandom`, which draws the station address, is
open to every capsule. `CAPSULE_OPTIONAL_CAPS = 0x100` (Debug) is granted
only by a `capsule-serial-debug` build; without it the `igc:` lines are
dropped. No Irq, Network, filesystem or admin authority.

## Privacy and persistence

Frames live in DMA buffers and IPC payloads only while they are handled.
The factory address is never used: a locally administered address is drawn
each boot, before either enable bit is written, and bring-up fails closed
without entropy. Nothing is stored.

## Runtime lifecycle

Discover, claim with Bus Master off, map, take DMA grants, then bring the
part up in the order of Linux (PCIe master stop, global reset, both queues
written off, address and filters, PHY power-up under the SW/FW semaphore,
link, MAC enables, both rings named, Bus Master on, TX queue, RX queue) and
serve IPC until the process ends. Queue 0 may come out of the reset
enabled, as Linux notes; it is turned off and read back on the clock, and
only a queue or engine that will not turn off ends the attempt.

A transmit watchdog runs on every send: frames in flight with the link up
and none completed for 5 s is a hung transmitter. Both queues are stood
down, the part reset, both rings restart from slot 0, and the part goes
back on the air under the same station address, Bus Master staying on.

Teardown is stand-down (both queues and engines off), reset, Bus Master off
(the masked Command write, which names the bits it changes; the plain one
only ORs bits on), then `MkDeviceRelease`, which is the real guard: it
clears Bus Master with a read-back before freeing every grant.

## Failure model

No device: one line and `EXIT_ABSENT`. A failing step gives the device back
as teardown does, logs `igc: <step>`, and the attempt is retried on the
shared bounded schedule; running out is `EXIT_GAVE_UP`. A hung transmitter
is logged (`tx hang, reset: done` or the step that failed), and a failed
reset is tried again a whole watchdog bound later. Link down and RX empty
are answers, not errors.

## Current implemented surface

Device table for 16 IDs, polled RX/TX on advanced one-buffer descriptors
with 2048-byte buffers, CRC stripped, short frames padded, PHY power-up
over MDIC, autonegotiation restarted, link state lines with 2500 decoded.

## Wire format

As `capsule_driver_e1000`: 20-byte NNET header, 4-byte status, per-op data.

## State ownership

The capsule owns the rings, buffers, register state and station address;
`net.core` and `net.l2` own protocol interpretation; the kernel owns grants.

## Operating rules

Frames only; no ARP, IP or socket logic here. Every wait is on the uptime
clock. Every step that can fail logs one `igc:` line.

## Release target

A signed, spawned raw-frame NIC service for the I225/I226 desktops and
laptops of 2019 onward.

## Release evidence

A real boot on one I225 or I226 machine with `log igc` showing the `up`
line and a `link up` line, and DHCP completing through `net.core`.

## Release checklist

- Sealed: its trust set was written at the 0.9.3.5 seal (nonos-data/trust/capsules/driver_igc.*).
- One I225/I226 boot photographed with the lines in `docs/drivers/ethernet/intel-igc.md`.

## Explicit non-goals today

No interrupts, MSI-X, multiple queues, jumbo frames, flow control, EEE,
Wake-on-LAN, VLAN, offloads, RSS, timestamping, or NVM access. Only the
first port of a multi-port board is taken.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: `cd userland/igc_proofs && cargo test`
- Not verified on any hardware. QEMU has no I225/I226 model.
