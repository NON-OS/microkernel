# capsule_driver_pcnet

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/pcnet_capsule`) embeds and spawns it under the `nonos-capsule-driver-pcnet` feature ([`src/hardware/pcnet_capsule/embed.rs:21`](../../src/hardware/pcnet_capsule/embed.rs#L21 "nonos-capsule-driver-pcnet")), which the `microkernel-driver-pcnet` build turns on ([`Cargo.toml:761`](../../Cargo.toml#L761 "nonos-capsule-driver-pcnet")), and net.core and net.l2 reach it through the card table ([`src/services/registry/nics.rs:55`](../../src/services/registry/nics.rs#L55 "driver.pcnet0")).
`microkernel-full-gui` lists it ([`Cargo.toml:1301`](../../Cargo.toml#L1301 "nonos-capsule-driver-pcnet")), so the standard, server and hardened profiles carry it; the airgapped profile drops every network feature, this one among them ([`tools/nix/config.nix:54`](../../tools/nix/config.nix#L54 "nonos-capsule-driver-pcnet"), [`tools/nix/config.nix:140`](../../tools/nix/config.nix#L140 "networkFeatures")).
Its certificate, manifest and v5 path trailer are committed under [`nonos-data/trust/capsules`](../../nonos-data/trust/capsules).

## Role

`capsule_driver_pcnet` drives the AMD PCnet family (Am79C970A PCnet-PCI II and Am79C973 PCnet-FAST III, PCI 1022:2000): the VirtualBox default network adapter and QEMU `pcnet` ([`userland/capsule_driver_pcnet/src/constants/pci.rs:17-21`](src/constants/pci.rs#L17-L21 "PCNET_DEVICE_ID")).
It sends and receives raw Ethernet frames for the stack capsules and contains no ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing or firewall policy.

```text
net.core / net.l2
    |
    | raw frame IPC (NNET)
    v
driver.pcnet0 -- BAR1 word registers, init block + descriptor DMA --> PCnet
    |
    `-- polled: no interrupt is bound, INEA never set
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire format, state and release](docs/lifecycle.md)

## Devices taken and refused

A record is taken only if it is vendor `0x1022`, device `0x2000`, a PCI function of class `0x02`, subclass `0x00`, with a BAR1 that is MMIO and at least 32 bytes long ([`userland/capsule_driver_pcnet/src/discover.rs:43-53`](src/discover.rs#L43-L53 "is_match")); the kernel classifies the same pair as `NetworkPcnet` ([`src/hardware/inventory/classify_network.rs:43`](../../src/hardware/inventory/classify_network.rs#L43 "NetworkPcnet")).
Discovery reads up to 128 records and takes the first match ([`userland/capsule_driver_pcnet/src/discover.rs:22-38`](src/discover.rs#L22-L38 "MAX_DEVICES")).
After the reset, CSR88 and CSR89 must carry the AMD code `0x003` in their low 12 bits, else the attempt fails with `chip id is not an AMD PCnet`; no part number is refused, `0x2621` being the 79C970A and `0x2625` the 79C973 ([`userland/capsule_driver_pcnet/src/init/chip.rs:23-36`](src/init/chip.rs#L23-L36 "part_number")).
The ISA parts (Am79C960/961) are not taken: only a PCI record matches ([`userland/capsule_driver_pcnet/src/discover.rs:47`](src/discover.rs#L47 "BUS_KIND_PCI")).

## Spawn and authority

At boot the kernel spawns the capsule only when the inventory holds a `NetworkPcnet` device ([`src/userspace/init/spawn_plan/vm/nic.rs:32`](../../src/userspace/init/spawn_plan/vm/nic.rs#L32 "NetworkPcnet")).
It registers `driver.pcnet0` on service port 4274 ([`src/hardware/pcnet_capsule/spawn.rs:35-36`](../../src/hardware/pcnet_capsule/spawn.rs#L35-L36 "SERVICE_PORT")) and asks for IPC, Memory, Driver, DeviceEnum, Mmio and Dma, plus Debug where the build has serial debug ([`src/hardware/pcnet_capsule/spawn.rs:57-63`](../../src/hardware/pcnet_capsule/spawn.rs#L57-L63 "requested_caps")); the manifest states the same set as `0xB8018` ([`userland/capsule_driver_pcnet/Capsule.mk:21`](Capsule.mk#L21 "CAPSULE_REQUIRED_CAPS")) and Debug `0x100` as optional ([`userland/capsule_driver_pcnet/Capsule.mk:25`](Capsule.mk#L25 "CAPSULE_OPTIONAL_CAPS")).
BAR1 is the memory-mapped twin of the I/O window in BAR0, so the capsule needs no port I/O ([`userland/capsule_driver_pcnet/src/constants/pci.rs:22-24`](src/constants/pci.rs#L22-L24 "MMIO_BAR")).

## What it owns

| Resource | Size and source |
|---|---|
| Device claim; one PCI Command write of Memory Space, Bus Master and INTx Disable | [`userland/capsule_driver_pcnet/src/setup/pci.rs:30-31`](src/setup/pci.rs#L30-L31 "COMMAND_BITS") |
| BAR1 window of 32 bytes (APROM, RDP, RAP, RESET, BDP), accessed 16 bits at a time | [`userland/capsule_driver_pcnet/src/setup/mmio.rs:28-29`](src/setup/mmio.rs#L28-L29 "WINDOW_BYTES"), [`userland/capsule_driver_pcnet/src/regs/mmio.rs:36-44`](src/regs/mmio.rs#L36-L44 "r16") |
| One coherent 4096-byte control page: the 28-byte init block at 0, RX ring at `0x100`, TX ring after it | [`userland/capsule_driver_pcnet/src/constants/layout.rs:23-27`](src/constants/layout.rs#L23-L27 "CONTROL_BYTES") |
| 32 RX and 32 TX descriptors of 16 bytes (SWSTYLE 2) | [`userland/capsule_driver_pcnet/src/constants/queue.rs:17-24`](src/constants/queue.rs#L17-L24 "RX_DESC_COUNT") |
| RX pool and TX pool of 32 buffers of 1536 bytes each | [`userland/capsule_driver_pcnet/src/constants/queue.rs:28-30`](src/constants/queue.rs#L28-L30 "BUFFER_LEN") |
| Interrupts: none; CSR3 masks every maskable cause | [`userland/capsule_driver_pcnet/src/setup/sequence.rs:19-20`](src/setup/sequence.rs#L19-L20 "No interrupt is bound"), [`userland/capsule_driver_pcnet/src/constants/csr.rs:45`](src/constants/csr.rs#L45 "CSR3_MASK_ALL") |

Every DMA grant is asked for below 4 GiB and given back if it lands higher, since the part takes 32-bit addresses.
A failing setup step gives back every earlier grant in reverse ([`userland/capsule_driver_pcnet/src/setup/dma.rs:35-48`](src/setup/dma.rs#L35-L48 "rollback")).

## IPC protocol

Requests arrive on inbox 0 and each reply goes to the sending capsule ([`userland/capsule_driver_pcnet/src/server/runner.rs:40`](src/server/runner.rs#L40 "ipc_recv_from"), [`userland/capsule_driver_pcnet/src/server/error.rs:23-24`](src/server/error.rs#L23-L24 "ipc_reply")).
The header is 20 bytes with magic `NNET` (`0x4E4E4554`) and version 1 ([`userland/capsule_driver_pcnet/src/protocol/header.rs:18-21`](src/protocol/header.rs#L18-L21 "MAGIC")); a reply echoes op, flags and request ID, then a 4-byte status ([`userland/capsule_driver_pcnet/src/protocol/encode.rs:22-29`](src/protocol/encode.rs#L22-L29 "encode_response_header")).
A header that does not decode gets `-22` (`E_INVAL`), a `payload_len` that disagrees with the bytes received gets `-90` (`E_MSGSIZE`), and an unknown op, `OP_STATS` (7) among them, gets `E_INVAL` ([`userland/capsule_driver_pcnet/src/server/runner.rs:45-62`](src/server/runner.rs#L45-L62 "E_MSGSIZE")).

| Op | Reply | Errors |
|---|---|---|
| 1 `OP_HEALTHCHECK` | status 0 while CSR0 shows RXON and TXON | `-5` (`E_IO`) once the part stopped itself ([`userland/capsule_driver_pcnet/src/server/handlers/health.rs:26-29`](src/server/handlers/health.rs#L26-L29 "CSR0_TXON")) |
| 2 `OP_LINK_STATUS` | 1 byte, `1` when BCR4.LEDOUT is set ([`userland/capsule_driver_pcnet/src/server/handlers/link_status.rs:30-35`](src/server/handlers/link_status.rs#L30-L35 "BCR4_LEDOUT")) | none |
| 3 `OP_MAC_ADDRESS` | the 6-byte drawn address ([`userland/capsule_driver_pcnet/src/server/handlers/mac_address.rs:32`](src/server/handlers/mac_address.rs#L32 "driver.mac")) | none |
| 4 `OP_TX_PACKET` | status 0 once queued | `E_INVAL` outside 14 to 1514 bytes, `-11` (`E_AGAIN`) when the ring is full ([`userland/capsule_driver_pcnet/src/server/handlers/tx_packet.rs:30-36`](src/server/handlers/tx_packet.rs#L30-L36 "E_AGAIN")) |
| 5 `OP_RX_PACKET` | `u32` length, then the frame | `E_AGAIN` when empty, `E_IO` for a dropped slot ([`userland/capsule_driver_pcnet/src/server/handlers/rx_packet.rs:27-33`](src/server/handlers/rx_packet.rs#L27-L33 "E_IO")) |
| 6 `OP_RX_BATCH` | `u32` count, then `u32` length and frame each | `E_INVAL` for a body of 1 to 3 bytes, `E_AGAIN` when empty ([`userland/capsule_driver_pcnet/src/server/handlers/rx_batch.rs:47-58`](src/server/handlers/rx_batch.rs#L47-L58 "E_AGAIN")) |

Op numbers: [`userland/capsule_driver_pcnet/src/protocol/ops.rs:19-27`](src/protocol/ops.rs#L19-L27 "OP_RX_BATCH"); status values: [`userland/capsule_driver_pcnet/src/protocol/errno.rs:20-23`](src/protocol/errno.rs#L20-L23 "E_MSGSIZE"). An empty `OP_RX_BATCH` body gets an empty batch; otherwise its first 4 bytes are a sequence number, and the same sender asking the same number again gets the kept batch resent ([`userland/capsule_driver_pcnet/src/server/handlers/rx_batch.rs:53-55`](src/server/handlers/rx_batch.rs#L53-L55 "k.seq == seq")); a batch holds at most 24 frames and 64 KiB ([`userland/capsule_driver_pcnet/src/protocol/limits.rs:27-30`](src/protocol/limits.rs#L27-L30 "BATCH_MAX_FRAMES")).

## Bring-up order

1. Setup: claim, PCI Command, BAR1 map, then the control page, RX pool and TX pool grants ([`userland/capsule_driver_pcnet/src/setup/sequence.rs:32-35`](src/setup/sequence.rs#L32-L35 "map_all")).
2. Reset: CSR0 STOP, a read of RESET, a 1 ms settle, then CSR0 must read STOP alone within 20 ms; BCR20 set to SWSTYLE 2 while stopped ([`userland/capsule_driver_pcnet/src/init/reset.rs:30-47`](src/init/reset.rs#L30-L47 "RESET_WAIT_MS")).
3. Chip ID from CSR88 and CSR89 ([`userland/capsule_driver_pcnet/src/init/run.rs:30`](src/init/run.rs#L30 "identify")).
4. Station address: six random bytes made locally administered, or `no entropy for station address`; the APROM is never read ([`userland/capsule_driver_pcnet/src/init/station_address.rs:24-31`](src/init/station_address.rs#L24-L31 "random_fill")).
5. Rings: every RX descriptor handed to the part, every TX descriptor emptied ([`userland/capsule_driver_pcnet/src/init/run.rs:39-40`](src/init/run.rs#L39-L40 "prime")).
6. Init block: mode 0 (broadcast received, not promiscuous), both ring lengths as log2, the address, a zero logical address filter, both ring addresses ([`userland/capsule_driver_pcnet/src/init/init_block.rs:30-40`](src/init/init_block.rs#L30-L40 "MODE_NORMAL")).
7. Start: CSR3 masks, CSR4 `0x0915`, CSR1 and CSR2 the init block address, CSR0 INIT; IDON within 20 ms, then IDON with STRT, and RXON with TXON within 20 ms ([`userland/capsule_driver_pcnet/src/init/start.rs:30-41`](src/init/start.rs#L30-L41 "IDON_WAIT_MS")).

The waits spin on the uptime clock rather than sleep ([`userland/capsule_driver_pcnet/src/init/hold.rs:23-27`](src/init/hold.rs#L23-L27 "spin_loop")).
A working attempt logs `driver.pcnet: up, part=<id> csr0=<value>` ([`userland/capsule_driver_pcnet/src/report/up.rs:22-26`](src/report/up.rs#L22-L26 "csr0=")).

## Receive path

A descriptor is taken only once the part cleared OWN; its head then moves on ([`userland/capsule_driver_pcnet/src/queue/rx_consume.rs:41-52`](src/queue/rx_consume.rs#L41-L52 "OWN")).
The length is MCNT less the 4-byte FCS; a descriptor with ERR, without both STP and ENP, or with a length under 14 or over 1514 bytes yields 0 and is dropped ([`userland/capsule_driver_pcnet/src/queue/rx_consume.rs:59-66`](src/queue/rx_consume.rs#L59-L66 "frame_len"), [`userland/capsule_driver_pcnet/src/constants/frame.rs:31-34`](src/constants/frame.rs#L31-L34 "FCS_LEN")).
A slot goes back with every field stored before OWN, which is stored last after a release fence ([`userland/capsule_driver_pcnet/src/queue/rx_prime.rs:31-46`](src/queue/rx_prime.rs#L31-L46 "recycle")).
A batch makes at most one pass over the ring and stops before the next full frame would pass the byte limit ([`userland/capsule_driver_pcnet/src/server/handlers/rx_fill.rs:38-55`](src/server/handlers/rx_fill.rs#L38-L55 "BATCH_MAX_BYTES")).

## Transmit path

The handler checks the length, reclaims every descriptor the part let go, and refuses with `E_AGAIN` when one more post would land on one it owns ([`userland/capsule_driver_pcnet/src/queue/tx_reclaim.rs:39-47`](src/queue/tx_reclaim.rs#L39-L47 "full")).
The frame is copied into its slot and zero-padded to 60 bytes in the buffer, since the QEMU model ignores CSR4 auto-pad ([`userland/capsule_driver_pcnet/src/server/handlers/tx_stage.rs:24-29`](src/server/handlers/tx_stage.rs#L24-L29 "MIN_WIRE_FRAME"), [`userland/capsule_driver_pcnet/src/constants/frame.rs:27-30`](src/constants/frame.rs#L27-L30 "MIN_WIRE_FRAME")).
The descriptor gets its address and byte count, then OWN with STP and ENP last ([`userland/capsule_driver_pcnet/src/queue/tx_post.rs:41-60`](src/queue/tx_post.rs#L41-L60 "post")), and CSR0 TDMD tells the part to look now ([`userland/capsule_driver_pcnet/src/server/handlers/tx_packet.rs:42-43`](src/server/handlers/tx_packet.rs#L42-L43 "CSR0_TDMD")). A descriptor given back after failed retries also frees its slot ([`userland/capsule_driver_pcnet/src/queue/tx_reclaim.rs:17-19`](src/queue/tx_reclaim.rs#L17-L19 "abandoned")).

## Link handling

Link state is BCR4.LEDOUT, which follows link status out of reset on both parts and is read on every `OP_LINK_STATUS`; a change logs one `driver.pcnet: link up` or `driver.pcnet: link down` line ([`userland/capsule_driver_pcnet/src/report/link.rs:29-34`](src/report/link.rs#L29-L34 "LINK_SEEN")). No speed or duplex is reported.

## Failure, retry and exit codes

A failing step returns its reason; the part is stopped and reset before every grant goes back in reverse ([`userland/capsule_driver_pcnet/src/init/finish.rs:25-32`](src/init/finish.rs#L25-L32 "release"), [`userland/capsule_driver_pcnet/src/setup/driver.rs:49-57`](src/setup/driver.rs#L49-L57 "CSR0_STOP")).
No line is logged per attempt. Attempts repeat for 10 000 ms from the first ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")), sleeping 100 ms doubling to a 3 200 ms cap between them ([`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")).

Exit codes: 1 when the heap does not initialise ([`userland/capsule_driver_pcnet/src/main.rs:35`](src/main.rs#L35 "EXIT_HEAP_INIT")); 2 with no PCnet, after `driver.pcnet: no controller present, not started` and with nothing claimed ([`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT"), [`userland/libc/src/bringup/say.rs:23`](../libc/src/bringup/say.rs#L23 "no controller present")); 6 when every attempt failed, after one line naming the last reason ([`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/say.rs:27`](../libc/src/bringup/say.rs#L27 "bring-up failed")).
Driver lines are one `mk_debug` write of at most 64 bytes ([`userland/capsule_driver_pcnet/src/report/line.rs:23`](src/report/line.rs#L23 "buf")).

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, multicast group filtering, interrupts, `OP_STATS`, or the ISA parts (Am79C960/961).

## Verification

- Build: `make -B nonos-mk-driver-pcnet`
- Proofs: [`userland/pcnet_proofs`](../pcnet_proofs/README.md) includes the driver files by path and replaces only the 16-bit window, with a model of the part after the Am79C970A data sheet and the QEMU pcnet ([`userland/pcnet_proofs/src/lib.rs:17-20`](../pcnet_proofs/src/lib.rs#L17-L20 "Am79C970A")): the init block layout, the PCI command write, the DMA32 and direction grants, receive with the FCS cut, transmit padding and reclaim, batches, and refusals that stop the part before grants go back. Run: `cd userland/pcnet_proofs && cargo test --release`.
- Static gate: `bash nonos-ci/run-static-checks.sh`
- QEMU: the 0.9.3 release evidence records a QEMU `pcnet` boot with `driver.pcnet: up, part=2621 csr0=0033`, `link up` and a DHCP lease through net.core ([evidence](../../docs/release-evidence/0.9.3/drivers/pcnet/README.md)). No physical card has run it.
