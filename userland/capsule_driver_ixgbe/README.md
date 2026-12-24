# capsule_driver_ixgbe

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/ixgbe_capsule`) embeds and spawns it under the `nonos-capsule-driver-ixgbe` feature ([`src/hardware/ixgbe_capsule/embed.rs:20`](../../src/hardware/ixgbe_capsule/embed.rs#L20 "nonos-capsule-driver-ixgbe")), which the `microkernel-driver-ixgbe` build turns on ([`Cargo.toml:740`](../../Cargo.toml#L740 "nonos-capsule-driver-ixgbe")), and net.core and net.l2 reach it through the card table ([`src/services/registry/nics.rs:53`](../../src/services/registry/nics.rs#L53 "driver.ixgbe_0")).
`microkernel-full-gui` lists it ([`Cargo.toml:1285`](../../Cargo.toml#L1285 "nonos-capsule-driver-ixgbe")), so the standard, server and hardened profiles carry it; the airgapped profile drops every network feature, this one among them ([`tools/nix/config.nix:55`](../../tools/nix/config.nix#L55 "nonos-capsule-driver-ixgbe"), [`tools/nix/config.nix:140`](../../tools/nix/config.nix#L140 "networkFeatures")).
Its certificate, manifest and v5 path trailer are committed under [`nonos-data/trust/capsules`](../../nonos-data/trust/capsules).

## Role

`capsule_driver_ixgbe` is the Intel 82599 (X520), X540 and X550 10GbE Ethernet driver capsule.
It owns the PCI function, BAR0, one advanced RX queue, one advanced TX queue and raw Ethernet frame movement, and stops at the frame boundary.
QEMU has no ixgbe device: this driver runs on hardware only ([`userland/ixgbe_proofs/src/lib.rs:23-24`](../ixgbe_proofs/src/lib.rs#L23-L24 "QEMU has no ixgbe device")).

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, the op set of driver.e1000_0)
    v
driver.ixgbe_0 -- broker MMIO + DMA rings --> 82599 / X540 / X550
    |
    `-- polled: no interrupt is bound
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Devices taken and refused

A record is taken only if it is an Intel (`0x8086`) PCI function of class `0x02`, subclass `0x00` ([`userland/capsule_driver_ixgbe/src/discover/support.rs:30-38`](src/discover/support.rs#L30-L38 "INTEL_VENDOR_ID")) whose device ID is in `IXGBE_PARTS`: 13 82599 IDs (KX4, KR, backplane, CX4, SFP+, XAUI, 10GBASE-T, QSFP+), two X540 and two X550 IDs, 17 in all ([`userland/capsule_driver_ixgbe/src/facts/ids.rs:26-44`](src/facts/ids.rs#L26-L44 "IXGBE_PARTS")).
The kernel classifies the same 17 IDs as `NetworkIxgbe` ([`src/hardware/inventory/intel_ethernet_ids.rs:57`](../../src/hardware/inventory/intel_ethernet_ids.rs#L57 "IXGBE_DEVICE_IDS")).
The 82598 (another register layout) and the X550EM parts (firmware- or external-PHY-managed links) are not in the table ([`userland/capsule_driver_ixgbe/src/facts/parts.rs:17-18`](src/facts/parts.rs#L17-L18 "X550EM")).
A record with no BAR, or a BAR0 that is not MMIO or has size 0, is skipped ([`userland/capsule_driver_ixgbe/src/discover/scan.rs:42-48`](src/discover/scan.rs#L42-L48 "BAR_KIND_MMIO")).
Discovery reads up to 128 device records ([`userland/capsule_driver_ixgbe/src/discover/scan.rs:28`](src/discover/scan.rs#L28 "MAX_DEVICES")) and returns the first match; one function is driven ([`userland/capsule_driver_ixgbe/src/discover/scan.rs:37-56`](src/discover/scan.rs#L37-L56 "return Some")).

## Spawn and authority

At boot the kernel spawns the capsule only when the inventory holds a `NetworkIxgbe` device ([`src/userspace/init/spawn_plan/drivers_nic/intel_pcie.rs:59`](../../src/userspace/init/spawn_plan/drivers_nic/intel_pcie.rs#L59 "NetworkIxgbe")).
It registers `driver.ixgbe_0` on service port 4248 ([`src/hardware/ixgbe_capsule/spawn.rs:33-34`](../../src/hardware/ixgbe_capsule/spawn.rs#L33-L34 "SERVICE_PORT")) and asks for IPC, Memory, Driver, DeviceEnum, Mmio and Dma, plus Debug where the build has serial debug ([`src/hardware/ixgbe_capsule/spawn.rs:54-61`](../../src/hardware/ixgbe_capsule/spawn.rs#L54-L61 "requested_caps")); the manifest states the same set as `0xB8018` ([`userland/capsule_driver_ixgbe/Capsule.mk:19`](Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS")) and Debug `0x100` as optional ([`userland/capsule_driver_ixgbe/Capsule.mk:22`](Capsule.mk#L22 "CAPSULE_OPTIONAL_CAPS")).

## What it owns

| Resource | Size and source |
|---|---|
| Device claim, with the PCI Command bits of its BARs kept plus Memory Space and Bus Master | [`userland/capsule_driver_ixgbe/src/setup/pci_command.rs:24-25`](src/setup/pci_command.rs#L24-L25 "command_value") |
| BAR0 register window, page-rounded BAR size | [`userland/capsule_driver_ixgbe/src/setup/mmio.rs:29-30`](src/setup/mmio.rs#L29-L30 "mmio_map_into") |
| RX ring, RX buffers, TX ring, TX buffers: four DMA grants, taken in that order | [`userland/capsule_driver_ixgbe/src/setup/dma.rs:49-64`](src/setup/dma.rs#L49-L64 "dma map refused") |
| 128 RX and 128 TX descriptors of 16 bytes | [`userland/capsule_driver_ixgbe/src/sizes/ring.rs:32-33`](src/sizes/ring.rs#L32-L33 "RX_DESC_COUNT"), [`userland/capsule_driver_ixgbe/src/sizes/ring.rs:21`](src/sizes/ring.rs#L21 "DESC_BYTES") |
| 2048-byte buffers, so each pool is 256 KiB, the 64-page ceiling of one network grant | [`userland/capsule_driver_ixgbe/src/sizes/ring.rs:42-46`](src/sizes/ring.rs#L42-L46 "RX_BUFFER_LEN"), [`userland/capsule_driver_ixgbe/src/sizes/ring.rs:36`](src/sizes/ring.rs#L36 "NETWORK_GRANT_BYTES") |
| Interrupts: none; every cause is masked through `EIMC` and its two extended registers | [`userland/capsule_driver_ixgbe/src/setup/sequence.rs:22-23`](src/setup/sequence.rs#L22-L23 "No interrupt line is bound"), [`userland/capsule_driver_ixgbe/src/bring/quiet.rs:68-72`](src/bring/quiet.rs#L68-L72 "mask_all") |

A failing setup step gives back every earlier grant in reverse ([`userland/capsule_driver_ixgbe/src/setup/rollback.rs:23-29`](src/setup/rollback.rs#L23-L29 "after")).
The 128-descriptor ring holds about 0.16 ms of full frames at 10 Gb/s against a 2 ms poll, so a busy link drops most of each gap until the stack drains faster ([`userland/capsule_driver_ixgbe/src/sizes/ring.rs:24-27`](src/sizes/ring.rs#L24-L27 "0.16 ms")).

## IPC protocol

Requests arrive on inbox 0 and each reply goes to the sending capsule ([`userland/capsule_driver_ixgbe/src/server/runner.rs:47`](src/server/runner.rs#L47 "ipc_recv_from"), [`userland/capsule_driver_ixgbe/src/server/error.rs:28-29`](src/server/error.rs#L28-L29 "ipc_reply")).
The header is 20 bytes with magic `NNET` (`0x4E4E4554`) and version 1 ([`userland/capsule_driver_ixgbe/src/protocol/header.rs:23-26`](src/protocol/header.rs#L23-L26 "MAGIC")); a reply echoes op, flags and request ID, then a 4-byte status ([`userland/capsule_driver_ixgbe/src/protocol/encode.rs:24-31`](src/protocol/encode.rs#L24-L31 "encode_response_header")).
A header that does not decode gets `-22` (`E_INVAL`); a `payload_len` that disagrees with the bytes received gets `-90` (`E_MSGSIZE`) ([`userland/capsule_driver_ixgbe/src/server/runner.rs:52-63`](src/server/runner.rs#L52-L63 "E_MSGSIZE")); an unknown op gets `E_INVAL` ([`userland/capsule_driver_ixgbe/src/server/dispatch.rs:44`](src/server/dispatch.rs#L44 "E_INVAL")).

| Op | Reply | Errors |
|---|---|---|
| 1 `OP_HEALTHCHECK` | status 0 | none |
| 2 `OP_LINK_STATUS` | 1 byte, `1` up, read live from LINKS ([`userland/capsule_driver_ixgbe/src/server/handlers/link_status.rs:33-38`](src/server/handlers/link_status.rs#L33-L38 "REG_LINKS")) | none |
| 3 `OP_MAC_ADDRESS` | the 6-byte drawn address ([`userland/capsule_driver_ixgbe/src/server/handlers/mac_address.rs:32-33`](src/server/handlers/mac_address.rs#L32-L33 "driver.mac")) | none |
| 4 `OP_TX_PACKET` | status 0 once queued | `E_INVAL` outside 14 to 1514 bytes, `-11` (`E_AGAIN`) when the ring is full ([`userland/capsule_driver_ixgbe/src/server/handlers/tx_packet.rs:41-52`](src/server/handlers/tx_packet.rs#L41-L52 "E_AGAIN")) |
| 5 `OP_RX_PACKET` | `u32` length, then the frame | `E_AGAIN` when empty, `-5` (`E_IO`) for a dropped slot ([`userland/capsule_driver_ixgbe/src/server/handlers/rx_packet.rs:39-55`](src/server/handlers/rx_packet.rs#L39-L55 "E_IO")) |
| 6 `OP_RX_BATCH` | `u32` count, then `u32` length and frame each | `E_INVAL` for a body not 0 or 4 bytes, `E_AGAIN` when empty ([`userland/capsule_driver_ixgbe/src/server/handlers/rx_batch.rs:51-66`](src/server/handlers/rx_batch.rs#L51-L66 "E_AGAIN")) |
| 7 `OP_STATS` | 48 bytes: STATUS, RXCTRL, DMATXCTL, queue 0 heads and tails, ring state, RXDCTL ([`userland/capsule_driver_ixgbe/src/server/handlers/stats.rs:51-64`](src/server/handlers/stats.rs#L51-L64 "REG_DMATXCTL")) | none |

Op numbers: [`userland/capsule_driver_ixgbe/src/protocol/ops.rs:22-29`](src/protocol/ops.rs#L22-L29 "OP_STATS"); status values: [`userland/capsule_driver_ixgbe/src/protocol/errno.rs:23-26`](src/protocol/errno.rs#L23-L26 "E_MSGSIZE"). An empty `OP_RX_BATCH` body gets an empty batch; a 4-byte body is a sequence number, and the same sender asking the same number again gets the kept batch resent ([`userland/capsule_driver_ixgbe/src/server/handlers/rx_batch.rs:57-58`](src/server/handlers/rx_batch.rs#L57-L58 "k.seq == seq")); a batch holds at most 128 frames and 64 KiB ([`userland/capsule_driver_ixgbe/src/protocol/limits.rs:37-39`](src/protocol/limits.rs#L37-L39 "BATCH_MAX_BYTES")).

## Bring-up order

Each attempt runs setup, then the stages in order; the first failing stage ends the attempt ([`userland/capsule_driver_ixgbe/src/bring/machine.rs:25-34`](src/bring/machine.rs#L25-L34 "bring_up"), [`userland/capsule_driver_ixgbe/src/bring/stage.rs:30-40`](src/bring/stage.rs#L30-L40 "Stage")).

1. Setup: claim, PCI Command write, BAR0 map, four DMA grants ([`userland/capsule_driver_ixgbe/src/setup/sequence.rs:34-38`](src/setup/sequence.rs#L34-L38 "claim")).
2. Reset: AUTOC read; RXEN cleared, causes masked, both queues off, `GIO_DIS` set and STATUS waited on for 80 ms ([`userland/capsule_driver_ixgbe/src/bring/quiet.rs:44-61`](src/bring/quiet.rs#L44-L61 "MASTER_DISABLE_MS")); `CTRL.RST` twice, each seen clear within 3 ms and followed by a 50 ms settle; the EEPROM auto read waited on for 10 ms, which only logs when late ([`userland/capsule_driver_ixgbe/src/bring/reset.rs:45-68`](src/bring/reset.rs#L45-L68 "RESET_SETTLE_MS")).
3. Mode: on the 82599 only, AUTOC written back with autonegotiation restarted when the reset changed it ([`userland/capsule_driver_ixgbe/src/bring/mode.rs:29-40`](src/bring/mode.rs#L29-L40 "AUTOC_AN_RESTART")).
4. Own: `CTRL_EXT.NS_DIS` and `DRV_LOAD` set ([`userland/capsule_driver_ixgbe/src/bring/own.rs:29-30`](src/bring/own.rs#L29-L30 "CTRL_EXT_DRV_LOAD")).
5. Address: six random bytes made locally administered, or the attempt fails with `no entropy for station address` ([`userland/capsule_driver_ixgbe/src/bring/address.rs:26-33`](src/bring/address.rs#L26-L33 "NO_ENTROPY")); receive address entries 1 to 127 cleared, entry 0 written with Address Valid, the 128 multicast words zeroed ([`userland/capsule_driver_ixgbe/src/bring/filters.rs:37-46`](src/bring/filters.rs#L37-L46 "RAR_ENTRIES")).
6. Settings: HLREG0 with TX CRC, RX CRC strip and TX pad, jumbo off; RSC ACK coalescing off; RDRXCTL CRC strip; broadcast accept ([`userland/capsule_driver_ixgbe/src/bring/settings.rs:34-42`](src/bring/settings.rs#L34-L42 "HLREG0_TXPADEN")).
7. TxRing: `DMATXCTL.TE`, then base, length, head and tail, the enable read back within 20 ms ([`userland/capsule_driver_ixgbe/src/bring/rings/tx.rs:49-67`](src/bring/rings/tx.rs#L49-L67 "QUEUE_ENABLE_MS")).
8. RxRing: the queue seen off within 20 ms ([`userland/capsule_driver_ixgbe/src/bring/rings/rx_off.rs:30-44`](src/bring/rings/rx_off.rs#L30-L44 "RX_NOT_DISABLED")), base and length, SRRCTL 2 KiB one-buffer, enable read back within 20 ms, then RDT moved to 127 so one slot stays empty ([`userland/capsule_driver_ixgbe/src/bring/rings/rx.rs:54-72`](src/bring/rings/rx.rs#L54-L72 "RX_DESC_COUNT")).
9. Receiver: RXEN set, on the 82599 inside a security-block hold waited on for 40 ms; a block that never reports ready does not stop the receiver ([`userland/capsule_driver_ixgbe/src/bring/receiver.rs:33-51`](src/bring/receiver.rs#L33-L51 "SECRX_MS")).

A working attempt logs `ixgbe: up <device id> link=<up|down>`, with no address in it ([`userland/capsule_driver_ixgbe/src/bring/announce.rs:34-36`](src/bring/announce.rs#L34-L36 "link=up")).

## Receive path

A slot is taken only once DD is set; then it is put back in read format and the head moves on ([`userland/capsule_driver_ixgbe/src/queue/rx_consume.rs:46-66`](src/queue/rx_consume.rs#L46-L66 "RXD_STAT_DD")).
A slot without EOP, with a CRC, length, byte, oversize or undersize error bit, a length of 0 or a length over 1514 bytes is dropped and counted ([`userland/capsule_driver_ixgbe/src/facts/rx.rs:31-37`](src/facts/rx.rs#L31-L37 "RXDEXT_ERR_FRAME_ERR_MASK"), [`userland/capsule_driver_ixgbe/src/queue/rx_wb.rs:42-56`](src/queue/rx_wb.rs#L42-L56 "Rx::Drop")); pieces of a long frame are never joined.
A batch looks at no more slots than the ring holds and stops before the next full frame would pass the byte limit; each slot goes back through RDT after its copy ([`userland/capsule_driver_ixgbe/src/queue/rx_batch.rs:49-67`](src/queue/rx_batch.rs#L49-L67 "give_back")).

## Transmit path

The handler checks the length, reclaims every slot whose DD is set, and refuses with `E_AGAIN` when one more post would reach a slot the part owns ([`userland/capsule_driver_ixgbe/src/queue/tx_reclaim.rs:44-53`](src/queue/tx_reclaim.rs#L44-L53 "full")).
The frame is copied as is, since HLREG0.TXPADEN pads short frames to 60 bytes ([`userland/capsule_driver_ixgbe/src/sizes/frame.rs:27-30`](src/sizes/frame.rs#L27-L30 "TXPADEN")); one advanced data descriptor carries EOP, IFCS and RS ([`userland/capsule_driver_ixgbe/src/queue/tx_encode.rs:29-36`](src/queue/tx_encode.rs#L29-L36 "cmd_type_len")); TDT moves after a release fence ([`userland/capsule_driver_ixgbe/src/server/handlers/tx_packet.rs:56-63`](src/server/handlers/tx_packet.rs#L56-L63 "REG_TDT")). The reply means queued, not sent.

## Link handling

LINKS gives link up and 10, 100, 1 000 or 10 000 Mb/s; on the X550 the non-standard bit turns the codes into 2 500 and 5 000 Mb/s; every link is full duplex ([`userland/capsule_driver_ixgbe/src/link/status.rs:31-42`](src/link/status.rs#L31-L42 "LINKS_SPEED_NON_STD")). Each `OP_LINK_STATUS` logs one `ixgbe: link up <speed>` or `ixgbe: link down` line when the state changed, two downs counting as the same ([`userland/capsule_driver_ixgbe/src/link/status.rs:46-51`](src/link/status.rs#L46-L51 "changed"), [`userland/capsule_driver_ixgbe/src/link/report.rs:31-35`](src/link/report.rs#L31-L35 "link up")).
Link down is an answer, not an error.

## Failure, retry and exit codes

A failing stage logs `ixgbe: <step>`, stands the part down (queues off, RXEN and `DMATXCTL.TE` cleared, causes masked, bus mastering stopped and waited on for 80 ms) and gives back every grant ([`userland/capsule_driver_ixgbe/src/bring/finish.rs:36-41`](src/bring/finish.rs#L36-L41 "stand_down"), [`userland/capsule_driver_ixgbe/src/bring/stand_down.rs:37-53`](src/bring/stand_down.rs#L37-L53 "DMATXCTL_TE")).
Attempts repeat for 10 000 ms from the first ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")), sleeping 100 ms doubling to a 3 200 ms cap between them ([`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")).

Exit codes: 1 when the heap does not initialise ([`userland/capsule_driver_ixgbe/src/main.rs:40`](src/main.rs#L40 "EXIT_HEAP_INIT")); 2 with no ixgbe part, after `driver.ixgbe: no controller present, not started` and with nothing claimed ([`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT"), [`userland/libc/src/bringup/say.rs:23`](../libc/src/bringup/say.rs#L23 "no controller present")); 6 when every attempt failed, after one line naming the last reason ([`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/say.rs:27`](../libc/src/bringup/say.rs#L27 "bring-up failed")).
Every `ixgbe: ` line is one `mk_debug` write and is cut at 128 bytes ([`userland/capsule_driver_ixgbe/src/log/line.rs:23-33`](src/log/line.rs#L23-L33 "ROOM")).

## Explicit non-goals today

No interrupts, MSI-X, multiple queues, DCB, VMDq or SR-IOV, jumbo frames, flow control, offloads, RSS, timestamping, EEPROM or PHY access.
No SFP+ module identification or setup: an 82599 SFP+ port runs in the mode firmware left in AUTOC, which a DA cable usually needs nothing more for and an optical module may.
No 82598 and no X550EM (firmware- or external-PHY-managed links). Only the first ixgbe function in the device list is taken.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: [`userland/ixgbe_proofs`](../ixgbe_proofs/README.md) compiles the driver files unmodified over a libc shim and runs the reset, link-mode, MAC and queue sequences against a register window in host memory, with a modelled part on a second thread ([`userland/ixgbe_proofs/src/lib.rs:19-23`](../ixgbe_proofs/src/lib.rs#L19-L23 "libc shim")); it also covers the ID table, LINKS decoding with NBASE-T, stand-down, descriptors, rings and request decode. Run: `cd userland/ixgbe_proofs && cargo test`.
- Not verified on any hardware.
