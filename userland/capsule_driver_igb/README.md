# capsule_driver_igb

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/igb_capsule`) embeds and spawns it under the `nonos-capsule-driver-igb` feature ([`src/hardware/igb_capsule/embed.rs:20`](../../src/hardware/igb_capsule/embed.rs#L20 "nonos-capsule-driver-igb")), which the `microkernel-driver-igb` build turns on ([`Cargo.toml:719`](../../Cargo.toml#L719 "nonos-capsule-driver-igb")), and net.core and net.l2 reach it through the card table ([`src/services/registry/nics.rs:52`](../../src/services/registry/nics.rs#L52 "driver.igb_0")).
`microkernel-full-gui` lists it ([`Cargo.toml:1282`](../../Cargo.toml#L1282 "nonos-capsule-driver-igb")), so the standard, server and hardened profiles carry it; the airgapped profile drops every network feature, this one among them ([`tools/nix/config.nix:55`](../../tools/nix/config.nix#L55 "nonos-capsule-driver-igb"), [`tools/nix/config.nix:140`](../../tools/nix/config.nix#L140 "networkFeatures")).
Its certificate, manifest and v5 path trailer are committed under [`nonos-data/trust/capsules`](../../nonos-data/trust/capsules).
Contracts, authority, runtime, wire, state, rules and release: [docs/contracts.md](docs/contracts.md).

## Role

`capsule_driver_igb` is the Intel 82575, 82576, 82580, I350, I210 and I211 GbE Ethernet driver capsule, for a copper port.
It owns the PCI function, BAR0, one advanced RX queue, one advanced TX queue and raw Ethernet frame movement, and stops at the frame boundary.
The QEMU `igb` device is an 82576 (`0x10C9`) and drives this path ([`userland/capsule_driver_igb/src/facts/ids.rs:51`](src/facts/ids.rs#L51 "0x10C9")).

```text
net.core / net.l2
    |
    | raw Ethernet IPC (NNET, the op set of driver.e1000_0)
    v
driver.igb_0 -- broker MMIO + DMA rings --> 82575 .. I211 (internal PHY)
    |
    `-- polled: no interrupt is bound
```

## Devices taken and refused

A record is a candidate only if it is an Intel (`0x8086`) PCI function of class `0x02`, subclass `0x00` ([`userland/capsule_driver_igb/src/discover/support.rs:31-38`](src/discover/support.rs#L31-L38 "INTEL_VENDOR_ID")) whose device ID is in `IGB_PARTS`: 35 IDs over seven MACs, each marked copper or other ([`userland/capsule_driver_igb/src/facts/ids.rs:26`](src/facts/ids.rs#L26 "IGB_PARTS")).
The kernel classifies the same 35 IDs as `NetworkIgb` ([`src/hardware/inventory/intel_ethernet_ids.rs:44`](../../src/hardware/inventory/intel_ethernet_ids.rs#L44 "IGB_DEVICE_IDS")).
The I225 and I226 belong to igc and are not taken ([`userland/capsule_driver_igb/src/discover/support.rs:30`](src/discover/support.rs#L30 "igc")).

| Kind | Result | Source |
|---|---|---|
| Copper port (82575, 82576, 82580, I350, I210, I211) | brought up | [`userland/capsule_driver_igb/src/facts/ids.rs:69-71`](src/facts/ids.rs#L69-L71 "is_copper") |
| Fiber, SerDes, SGMII, backplane ID (every I354 ID among them) | listed as `Other`, taken only when no copper port exists; the Port stage then refuses it | [`userland/capsule_driver_igb/src/discover/choose.rs:22-31`](src/discover/choose.rs#L22-L31 "choose") |
| Port whose `CTRL_EXT` link mode is 1000BASE-KX, SGMII or SerDes | refused by name: `1000BASE-KX port, not driven: copper only` and the like | [`userland/capsule_driver_igb/src/bring/port.rs:31-37`](src/bring/port.rs#L31-L37 "refusal") |
| 82575 with no NVM (`EECD.PRES` clear) | refused: it needs an init script not carried here | [`userland/capsule_driver_igb/src/bring/reset.rs:61-63`](src/bring/reset.rs#L61-L63 "NO_NVM_82575") |
| Record with no BAR, or BAR0 not MMIO or of size 0 | skipped | [`userland/capsule_driver_igb/src/discover/scan.rs:47-53`](src/discover/scan.rs#L47-L53 "BAR_KIND_MMIO") |

Discovery reads up to 128 device records ([`userland/capsule_driver_igb/src/discover/scan.rs:30`](src/discover/scan.rs#L30 "MAX_DEVICES")) and takes the first copper port, else the first candidate of any media ([`userland/capsule_driver_igb/src/discover/scan.rs:39`](src/discover/scan.rs#L39 "is_copper")); one function is driven.

## Spawn and authority

At boot the kernel spawns the capsule only when the inventory holds a `NetworkIgb` device ([`src/userspace/init/spawn_plan/drivers_nic/intel_pcie.rs:42`](../../src/userspace/init/spawn_plan/drivers_nic/intel_pcie.rs#L42 "NetworkIgb")).
It registers `driver.igb_0` on service port 4242 ([`src/hardware/igb_capsule/spawn.rs:33-34`](../../src/hardware/igb_capsule/spawn.rs#L33-L34 "SERVICE_PORT")) and asks for IPC, Memory, Driver, DeviceEnum, Mmio and Dma, plus Debug where the build has serial debug ([`src/hardware/igb_capsule/spawn.rs:54-61`](../../src/hardware/igb_capsule/spawn.rs#L54-L61 "requested_caps")); the manifest states the same set as `0xB8018` ([`userland/capsule_driver_igb/Capsule.mk:25`](Capsule.mk#L25 "CAPSULE_REQUIRED_CAPS")) and Debug `0x100` as optional ([`userland/capsule_driver_igb/Capsule.mk:30`](Capsule.mk#L30 "CAPSULE_OPTIONAL_CAPS")).

## What it owns

| Resource | Size and source |
|---|---|
| Device claim, with the PCI Command bits of its BARs kept plus Memory Space and Bus Master | [`userland/capsule_driver_igb/src/setup/pci_command.rs:24-25`](src/setup/pci_command.rs#L24-L25 "command_value") |
| BAR0 register window, page-rounded BAR size | [`userland/capsule_driver_igb/src/setup/mmio.rs:29-30`](src/setup/mmio.rs#L29-L30 "mmio_map_into") |
| RX ring, RX buffers, TX ring, TX buffers: four DMA grants, taken in that order | [`userland/capsule_driver_igb/src/setup/dma.rs:49-64`](src/setup/dma.rs#L49-L64 "dma map refused") |
| 128 RX and 128 TX descriptors of 16 bytes | [`userland/capsule_driver_igb/src/sizes/ring.rs:31-32`](src/sizes/ring.rs#L31-L32 "RX_DESC_COUNT"), [`userland/capsule_driver_igb/src/sizes/ring.rs:21`](src/sizes/ring.rs#L21 "DESC_BYTES") |
| 2048-byte buffers, so each pool is 256 KiB, the 64-page ceiling of one network grant | [`userland/capsule_driver_igb/src/sizes/ring.rs:41-45`](src/sizes/ring.rs#L41-L45 "RX_BUFFER_LEN"), [`userland/capsule_driver_igb/src/sizes/ring.rs:35`](src/sizes/ring.rs#L35 "NETWORK_GRANT_BYTES") |
| Interrupts: none; the driver polls and every cause is masked through `IMC` | [`userland/capsule_driver_igb/src/setup/sequence.rs:22-23`](src/setup/sequence.rs#L22-L23 "No interrupt line is bound"), [`userland/capsule_driver_igb/src/bring/quiet.rs:57`](src/bring/quiet.rs#L57 "REG_IMC") |

A failing setup step gives back every earlier grant in reverse ([`userland/capsule_driver_igb/src/setup/rollback.rs:23-29`](src/setup/rollback.rs#L23-L29 "after")).

## IPC protocol

Requests arrive on inbox 0 and each reply goes to the sending capsule ([`userland/capsule_driver_igb/src/server/runner.rs:47`](src/server/runner.rs#L47 "ipc_recv_from"), [`userland/capsule_driver_igb/src/server/error.rs:28-29`](src/server/error.rs#L28-L29 "ipc_reply")).
The header is 20 bytes with magic `NNET` (`0x4E4E4554`) and version 1 ([`userland/capsule_driver_igb/src/protocol/header.rs:23-26`](src/protocol/header.rs#L23-L26 "MAGIC")); a reply echoes op, flags and request ID, then a 4-byte status ([`userland/capsule_driver_igb/src/protocol/encode.rs:24-31`](src/protocol/encode.rs#L24-L31 "encode_response_header")).
A header that does not decode gets `-22` (`E_INVAL`); a `payload_len` that disagrees with the bytes received gets `-90` (`E_MSGSIZE`) ([`userland/capsule_driver_igb/src/server/runner.rs:52-63`](src/server/runner.rs#L52-L63 "E_MSGSIZE")); an unknown op gets `E_INVAL` ([`userland/capsule_driver_igb/src/server/dispatch.rs:44`](src/server/dispatch.rs#L44 "E_INVAL")).

| Op | Reply | Errors |
|---|---|---|
| 1 `OP_HEALTHCHECK` | status 0 | none |
| 2 `OP_LINK_STATUS` | 1 byte, `1` up, read live from STATUS ([`userland/capsule_driver_igb/src/server/handlers/link_status.rs:33-38`](src/server/handlers/link_status.rs#L33-L38 "LINK_STATUS_PAYLOAD_LEN")) | none |
| 3 `OP_MAC_ADDRESS` | the 6-byte drawn address ([`userland/capsule_driver_igb/src/server/handlers/mac_address.rs:32-33`](src/server/handlers/mac_address.rs#L32-L33 "driver.mac")) | none |
| 4 `OP_TX_PACKET` | status 0 once queued | `E_INVAL` outside 14 to 1514 bytes, `-11` (`E_AGAIN`) when the ring is full ([`userland/capsule_driver_igb/src/server/handlers/tx_packet.rs:42-53`](src/server/handlers/tx_packet.rs#L42-L53 "E_AGAIN")) |
| 5 `OP_RX_PACKET` | `u32` length, then the frame | `E_AGAIN` when empty, `-5` (`E_IO`) for a dropped slot ([`userland/capsule_driver_igb/src/server/handlers/rx_packet.rs:39-55`](src/server/handlers/rx_packet.rs#L39-L55 "E_IO")) |
| 6 `OP_RX_BATCH` | `u32` count, then `u32` length and frame each | `E_INVAL` for a body not 0 or 4 bytes, `E_AGAIN` when empty ([`userland/capsule_driver_igb/src/server/handlers/rx_batch.rs:51-66`](src/server/handlers/rx_batch.rs#L51-L66 "E_AGAIN")) |
| 7 `OP_STATS` | 48 bytes: twelve live register and ring words ([`userland/capsule_driver_igb/src/server/handlers/stats.rs:50-63`](src/server/handlers/stats.rs#L50-L63 "REG_RXDCTL")) | none |

Op numbers: [`userland/capsule_driver_igb/src/protocol/ops.rs:22-29`](src/protocol/ops.rs#L22-L29 "OP_STATS"); status values: [`userland/capsule_driver_igb/src/protocol/errno.rs:23-26`](src/protocol/errno.rs#L23-L26 "E_MSGSIZE"). An empty `OP_RX_BATCH` body asks only whether batches are served and gets an empty batch; a 4-byte body is a sequence number, and the same sender asking the same number again gets the kept batch resent ([`userland/capsule_driver_igb/src/server/handlers/rx_batch.rs:57-58`](src/server/handlers/rx_batch.rs#L57-L58 "k.seq == seq")); a batch holds at most 128 frames and 64 KiB ([`userland/capsule_driver_igb/src/protocol/limits.rs:37-39`](src/protocol/limits.rs#L37-L39 "BATCH_MAX_BYTES")).

## Bring-up order

Each attempt runs setup, then the stages in order; the first failing stage ends the attempt ([`userland/capsule_driver_igb/src/bring/machine.rs:25-31`](src/bring/machine.rs#L25-L31 "bring_up"), [`userland/capsule_driver_igb/src/bring/stage.rs:30-40`](src/bring/stage.rs#L30-L40 "Stage")).

1. Setup: claim, PCI Command write, BAR0 map, four DMA grants ([`userland/capsule_driver_igb/src/setup/sequence.rs:34-38`](src/setup/sequence.rs#L34-L38 "claim")).
2. Reset: `GIO_MASTER_DISABLE`, then STATUS waited on for 80 ms ([`userland/capsule_driver_igb/src/bring/quiet.rs:44-52`](src/bring/quiet.rs#L44-L52 "MASTER_DISABLE_MS")); causes masked, RCTL and TCTL stopped, 10 ms settle ([`userland/capsule_driver_igb/src/bring/quiet.rs:57-62`](src/bring/quiet.rs#L57-L62 "QUIESCE_SETTLE_MS")); `CTRL.RST`, then up to 20 ms for the NVM auto read, which only logs when late ([`userland/capsule_driver_igb/src/bring/reset.rs:50-58`](src/bring/reset.rs#L50-L58 "AUTO_READ_LATE")).
3. Port: `CTRL_EXT` link mode must be copper ([`userland/capsule_driver_igb/src/bring/port.rs:40-44`](src/bring/port.rs#L40-L44 "copper")).
4. Address: six random bytes made locally administered, or the attempt fails with `no entropy for station address` ([`userland/capsule_driver_igb/src/bring/address.rs:26-33`](src/bring/address.rs#L26-L33 "NO_ENTROPY")); every other receive address entry cleared (16, 24 or 32 by MAC), entry 0 written with Address Valid, the 128 multicast words zeroed ([`userland/capsule_driver_igb/src/bring/filters.rs:38-47`](src/bring/filters.rs#L38-L47 "rar_entries"), [`userland/capsule_driver_igb/src/facts/parts.rs:53-58`](src/facts/parts.rs#L53-L58 "rar_entries")).
5. Link: forced speed and duplex cleared, `CTRL.SLU` set, Go Link Disconnect cleared on the 82580, I350, I210 and I211, `DRV_LOAD` set ([`userland/capsule_driver_igb/src/bring/link.rs:31-39`](src/bring/link.rs#L31-L39 "CTRL_EXT_DRV_LOAD")).
6. Phy: the SW_FW_SYNC bit of this port taken under SWSM, retried every 5 ms for up to 1 s ([`userland/capsule_driver_igb/src/bring/phy/owner.rs:44-66`](src/bring/phy/owner.rs#L44-L66 "SWFW_RETRY_MS")); BMCR read and written back with power-down clear and autonegotiation enabled and restarted, page 0 selected first on the I210 and I211; the lock goes back either way ([`userland/capsule_driver_igb/src/bring/phy/wake.rs:38-53`](src/bring/phy/wake.rs#L38-L53 "bmcr_on")). Each MDIC cycle has 100 ms ([`userland/capsule_driver_igb/src/facts/bounds.rs:38`](src/facts/bounds.rs#L38 "MDIC_MS")).
7. Engines: TCTL with pad, retransmit on late collision and collision threshold 15; RCTL with broadcast accept and CRC strip, long packets off ([`userland/capsule_driver_igb/src/bring/engines.rs:36-44`](src/bring/engines.rs#L36-L44 "RCTL_SECRC")).
8. TxRing, then RxRing: base, length, head and tail written, the queue enable read back within 100 ms ([`userland/capsule_driver_igb/src/bring/rings/tx.rs:49-62`](src/bring/rings/tx.rs#L49-L62 "QUEUE_ENABLE_MS")); SRRCTL set to 2 KiB one-buffer, and RDT moved to 127 so one slot stays empty ([`userland/capsule_driver_igb/src/bring/rings/rx.rs:58-69`](src/bring/rings/rx.rs#L58-L69 "RX_DESC_COUNT")).

A working attempt logs `igb: up <device id> link=<up|down>`, with no address in it ([`userland/capsule_driver_igb/src/bring/announce.rs:34-36`](src/bring/announce.rs#L34-L36 "link=up")).

## Receive path

A slot is taken only once DD is set; then it is put back in read format and the head moves on ([`userland/capsule_driver_igb/src/queue/rx_consume.rs:46-66`](src/queue/rx_consume.rs#L46-L66 "RXD_STAT_DD")).
A slot without EOP, with a frame error bit, a length of 0 or a length over 1514 bytes is dropped and counted ([`userland/capsule_driver_igb/src/queue/rx_wb.rs:42-56`](src/queue/rx_wb.rs#L42-L56 "RXDEXT_ERR_FRAME_ERR_MASK"), [`userland/capsule_driver_igb/src/queue/rx_consume.rs:74-85`](src/queue/rx_consume.rs#L74-L85 "dropped")); pieces of a long frame are never joined.
A batch looks at no more slots than the ring holds and stops before the next full frame would pass the byte limit; each slot goes back through RDT after its copy ([`userland/capsule_driver_igb/src/queue/rx_batch.rs:49-67`](src/queue/rx_batch.rs#L49-L67 "give_back")).

## Transmit path

The handler checks the length, reclaims every slot whose DD is set, and refuses with `E_AGAIN` when one more post would reach a slot the part owns ([`userland/capsule_driver_igb/src/queue/tx_reclaim.rs:44-53`](src/queue/tx_reclaim.rs#L44-L53 "full")).
The frame is copied into its slot and zero-padded to 17 bytes, the shortest buffer the transmit DMA takes ([`userland/capsule_driver_igb/src/queue/tx_pad.rs:25-34`](src/queue/tx_pad.rs#L25-L34 "MIN_WIRE_LEN")); one advanced data descriptor carries EOP, IFCS and RS ([`userland/capsule_driver_igb/src/queue/tx_encode.rs:29-36`](src/queue/tx_encode.rs#L29-L36 "cmd_type_len")); TDT moves after a release fence ([`userland/capsule_driver_igb/src/server/handlers/tx_packet.rs:61-67`](src/server/handlers/tx_packet.rs#L61-L67 "REG_TDT")). The reply means queued, not sent.

## Link handling

STATUS gives link up, 10, 100 or 1000 Mb/s and duplex ([`userland/capsule_driver_igb/src/link/status.rs:30-39`](src/link/status.rs#L30-L39 "decode")). Each `OP_LINK_STATUS` logs one `igb: link up <speed> <full|half>` or `igb: link down` line when the state changed, two downs counting as the same ([`userland/capsule_driver_igb/src/link/status.rs:43-48`](src/link/status.rs#L43-L48 "changed"), [`userland/capsule_driver_igb/src/link/report.rs:31-36`](src/link/report.rs#L31-L36 "link up")).
Link down is an answer, not an error; with the link down the part holds TX descriptors and writes no DD ([`userland/capsule_driver_igb/src/queue/tx_reclaim.rs:17-19`](src/queue/tx_reclaim.rs#L17-L19 "with the link down")).

## Failure, retry and exit codes

A failing stage logs `igb: <step>`, stands the part down (queues and engines off, causes masked, bus mastering stopped and waited on for 80 ms) and gives back every grant ([`userland/capsule_driver_igb/src/bring/finish.rs:36-41`](src/bring/finish.rs#L36-L41 "stand_down"), [`userland/capsule_driver_igb/src/bring/stand_down.rs:37-51`](src/bring/stand_down.rs#L37-L51 "GIO_MASTER_DISABLE")).
Attempts repeat for 10 000 ms from the first ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")), sleeping 100 ms doubling to a 3 200 ms cap between them ([`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")).

Exit codes: 1 when the heap does not initialise ([`userland/capsule_driver_igb/src/main.rs:40`](src/main.rs#L40 "EXIT_HEAP_INIT")); 2 with no igb part, after `driver.igb: no controller present, not started` and with nothing claimed ([`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT"), [`userland/libc/src/bringup/say.rs:23`](../libc/src/bringup/say.rs#L23 "no controller present")); 6 when every attempt failed, after one line naming the last reason ([`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/say.rs:27`](../libc/src/bringup/say.rs#L27 "bring-up failed")).
Every `igb: ` line is one `mk_debug` write and is cut at 128 bytes ([`userland/capsule_driver_igb/src/log/line.rs:23-33`](src/log/line.rs#L23-L33 "ROOM")).

## Explicit non-goals today

No interrupts, MSI-X, multiple queues, VMDq or SR-IOV, jumbo frames, flow control, EEE, Wake-on-LAN, VLAN, offloads, RSS, timestamping, or NVM access. No fiber, SerDes, SGMII or backplane port. One function is driven: the first copper port, else the first listed port, which bring-up then refuses.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: [`userland/igb_proofs`](../igb_proofs/README.md) compiles the driver files unmodified over a libc shim and runs them against a BAR0 window in host memory, with a modelled part and an MDIC PHY on a second thread ([`userland/igb_proofs/src/lib.rs:19-23`](../igb_proofs/src/lib.rs#L19-L23 "libc shim")): the ID table, copper-first discovery, stage order, reset and NVM, MDIC and SW_FW_SYNC, the receive write-back, batch limits, transmit encode, pad and wrap, request decode, and the bounds quoted in error lines. Run: `cd userland/igb_proofs && cargo test`.
- QEMU: the 0.9.3 release evidence records a QEMU `igb` boot with `igb: up 10c9 link=down` and a DHCP lease through net.core ([evidence](../../docs/release-evidence/0.9.3/drivers/igb/README.md)).
- Not verified on any hardware.
