# capsule_driver_tulip

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/tulip_capsule`) embeds and spawns it under the `nonos-capsule-driver-tulip` feature ([`src/hardware/tulip_capsule/embed.rs:21`](../../src/hardware/tulip_capsule/embed.rs#L21 "nonos-capsule-driver-tulip")), which the `microkernel-driver-tulip` build turns on ([`Cargo.toml:775`](../../Cargo.toml#L775 "nonos-capsule-driver-tulip")), and net.core and net.l2 reach it through the card table ([`src/services/registry/nics.rs:57`](../../src/services/registry/nics.rs#L57 "driver.tulip0")).
`microkernel-full-gui` lists it ([`Cargo.toml:1303`](../../Cargo.toml#L1303 "nonos-capsule-driver-tulip")), so the standard, server and hardened profiles carry it; the airgapped profile drops every network feature, this one among them ([`tools/nix/config.nix:54`](../../tools/nix/config.nix#L54 "nonos-capsule-driver-tulip"), [`tools/nix/config.nix:140`](../../tools/nix/config.nix#L140 "networkFeatures")).
Its certificate, manifest and v5 path trailer are committed under [`nonos-data/trust/capsules`](../../nonos-data/trust/capsules).

## Role

`capsule_driver_tulip` drives the DEC 21140 and 21143 ("tulip", PCI 1011:0009 and 1011:0019): the Hyper-V legacy network adapter (a 21140A), which generation 1 virtual machines use before their synthetic one is up, and QEMU `tulip` (a 21143) ([`userland/capsule_driver_tulip/src/constants/pci.rs:17-21`](src/constants/pci.rs#L17-L21 "DEC_21143")).
It sends and receives raw Ethernet frames for the stack capsules and contains no ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing or firewall policy.

```text
net.core / net.l2
    |
    | raw frame IPC (NNET)
    v
driver.tulip0 -- BAR1 CSR window + descriptor DMA --> 21140 / 21143
    |
    `-- polled: CSR7 masks every interrupt, no line is bound
```

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Devices taken and refused

A record is taken only if it is vendor `0x1011`, device `0x0009` or `0x0019`, a PCI function of class `0x02`, subclass `0x00`, with a BAR1 that is MMIO and at least 128 bytes long ([`userland/capsule_driver_tulip/src/discover.rs:45-55`](src/discover.rs#L45-L55 "is_match")); the kernel classifies the same pairs as `NetworkTulip` ([`src/hardware/inventory/classify_network.rs:46`](../../src/hardware/inventory/classify_network.rs#L46 "NetworkTulip")).
Discovery reads up to 128 records and takes the first match ([`userland/capsule_driver_tulip/src/discover.rs:22-40`](src/discover.rs#L22-L40 "MAX_DEVICES")).
The 21040 and 21041 have other device IDs and are not taken ([`userland/capsule_driver_tulip/src/discover.rs:48`](src/discover.rs#L48 "DEC_21140")).
Out of the reset both the receive and transmit processes must read stopped in CSR5, which also tells a 21x4x apart from anything else at the address ([`userland/capsule_driver_tulip/src/init/reset.rs:17-19`](src/init/reset.rs#L17-L19 "21x4x")).

## Spawn and authority

At boot the kernel spawns the capsule only when the inventory holds a `NetworkTulip` device ([`src/userspace/init/spawn_plan/vm/nic.rs:66`](../../src/userspace/init/spawn_plan/vm/nic.rs#L66 "NetworkTulip")).
It registers `driver.tulip0` on service port 4286 ([`src/hardware/tulip_capsule/spawn.rs:35-36`](../../src/hardware/tulip_capsule/spawn.rs#L35-L36 "SERVICE_PORT")) and asks for IPC, Memory, Driver, DeviceEnum, Mmio and Dma, plus Debug where the build has serial debug ([`src/hardware/tulip_capsule/spawn.rs:57-63`](../../src/hardware/tulip_capsule/spawn.rs#L57-L63 "requested_caps")); the manifest states the same set as `0xB8018` ([`userland/capsule_driver_tulip/Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")) and Debug `0x100` as optional ([`userland/capsule_driver_tulip/Capsule.mk:21`](Capsule.mk#L21 "CAPSULE_OPTIONAL_CAPS")).
BAR1 is the memory-mapped twin of the I/O window in BAR0, so the capsule needs no port I/O ([`userland/capsule_driver_tulip/src/constants/pci.rs:22-24`](src/constants/pci.rs#L22-L24 "MMIO_BAR")).

## What it owns

| Resource | Size and source |
|---|---|
| Device claim; one PCI Command write of Memory Space, Bus Master and INTx Disable | [`userland/capsule_driver_tulip/src/setup/pci.rs:30-31`](src/setup/pci.rs#L30-L31 "COMMAND_BITS") |
| BAR1 window of 128 bytes: CSR0 to CSR15, 8 bytes apart, each a 32-bit register | [`userland/capsule_driver_tulip/src/setup/mmio.rs:28-29`](src/setup/mmio.rs#L28-L29 "WINDOW_BYTES"), [`userland/capsule_driver_tulip/src/regs/csr.rs:36-46`](src/regs/csr.rs#L36-L46 "set_csr") |
| One coherent 4096-byte control page holding both rings back to back | [`userland/capsule_driver_tulip/src/constants/layout.rs:22-24`](src/constants/layout.rs#L22-L24 "CONTROL_BYTES") |
| 32 RX and 32 TX descriptors of 16 bytes, buffer 1 only | [`userland/capsule_driver_tulip/src/constants/queue.rs:17-20`](src/constants/queue.rs#L17-L20 "RX_DESC_COUNT"), [`userland/capsule_driver_tulip/src/queue/layout.rs:23-28`](src/queue/layout.rs#L23-L28 "buf1") |
| RX pool and TX pool of 32 buffers of 1536 bytes each | [`userland/capsule_driver_tulip/src/constants/queue.rs:24-26`](src/constants/queue.rs#L24-L26 "BUFFER_LEN") |
| Interrupts: none; CSR7 is written 0 and every CSR5 status bit cleared | [`userland/capsule_driver_tulip/src/init/reset.rs:49-51`](src/init/reset.rs#L49-L51 "CSR5_CLEAR_ALL") |

Every DMA grant is asked for below 4 GiB and given back if it lands higher, since CSR3, CSR4 and the descriptors take 32-bit addresses.
A failing setup step gives back every earlier grant in reverse ([`userland/capsule_driver_tulip/src/setup/dma.rs:35-48`](src/setup/dma.rs#L35-L48 "rollback")).

## IPC protocol

Requests arrive on inbox 0 and each reply goes to the sending capsule ([`userland/capsule_driver_tulip/src/server/runner.rs:40`](src/server/runner.rs#L40 "ipc_recv_from"), [`userland/capsule_driver_tulip/src/server/error.rs:23-24`](src/server/error.rs#L23-L24 "ipc_reply")).
The header is 20 bytes with magic `NNET` (`0x4E4E4554`) and version 1 ([`userland/capsule_driver_tulip/src/protocol/header.rs:18-21`](src/protocol/header.rs#L18-L21 "MAGIC")); a reply echoes op, flags and request ID, then a 4-byte status ([`userland/capsule_driver_tulip/src/protocol/encode.rs:22-29`](src/protocol/encode.rs#L22-L29 "encode_response_header")).
A header that does not decode gets `-22` (`E_INVAL`), a `payload_len` that disagrees with the bytes received gets `-90` (`E_MSGSIZE`), and an unknown op, `OP_STATS` (7) among them, gets `E_INVAL` ([`userland/capsule_driver_tulip/src/server/runner.rs:45-62`](src/server/runner.rs#L45-L62 "E_MSGSIZE")).

| Op | Reply | Errors |
|---|---|---|
| 1 `OP_HEALTHCHECK` | status 0 while both processes run with no fatal bus error | `-5` (`E_IO`) otherwise ([`userland/capsule_driver_tulip/src/server/handlers/health.rs:27-29`](src/server/handlers/health.rs#L27-L29 "running")) |
| 2 `OP_LINK_STATUS` | 1 byte, `1` while both processes run ([`userland/capsule_driver_tulip/src/server/handlers/link_status.rs:32-38`](src/server/handlers/link_status.rs#L32-L38 "running")) | none |
| 3 `OP_MAC_ADDRESS` | the 6-byte drawn address ([`userland/capsule_driver_tulip/src/server/handlers/mac_address.rs:32`](src/server/handlers/mac_address.rs#L32 "driver.mac")) | none |
| 4 `OP_TX_PACKET` | status 0 once queued | `E_INVAL` outside 14 to 1514 bytes, `-11` (`E_AGAIN`) when the ring is full ([`userland/capsule_driver_tulip/src/server/handlers/tx_packet.rs:29-35`](src/server/handlers/tx_packet.rs#L29-L35 "E_AGAIN")) |
| 5 `OP_RX_PACKET` | `u32` length, then the frame | `E_AGAIN` when empty, `E_IO` for a dropped slot ([`userland/capsule_driver_tulip/src/server/handlers/rx_packet.rs:27-33`](src/server/handlers/rx_packet.rs#L27-L33 "E_IO")) |
| 6 `OP_RX_BATCH` | `u32` count, then `u32` length and frame each | `E_INVAL` for a body of 1 to 3 bytes, `E_AGAIN` when empty ([`userland/capsule_driver_tulip/src/server/handlers/rx_batch.rs:47-58`](src/server/handlers/rx_batch.rs#L47-L58 "E_AGAIN")) |

Op numbers: [`userland/capsule_driver_tulip/src/protocol/ops.rs:19-27`](src/protocol/ops.rs#L19-L27 "OP_RX_BATCH"); status values: [`userland/capsule_driver_tulip/src/protocol/errno.rs:20-23`](src/protocol/errno.rs#L20-L23 "E_MSGSIZE"). An empty `OP_RX_BATCH` body gets an empty batch; otherwise its first 4 bytes are a sequence number, and the same sender asking the same number again gets the kept batch resent ([`userland/capsule_driver_tulip/src/server/handlers/rx_batch.rs:53-55`](src/server/handlers/rx_batch.rs#L53-L55 "k.seq == seq")); a batch holds at most 24 frames and 64 KiB ([`userland/capsule_driver_tulip/src/protocol/limits.rs:27-30`](src/protocol/limits.rs#L27-L30 "BATCH_MAX_FRAMES")).

## Bring-up order

1. Setup: claim, PCI Command, BAR1 map, then the control page, RX pool and TX pool grants ([`userland/capsule_driver_tulip/src/setup/sequence.rs:32-35`](src/setup/sequence.rs#L32-L35 "map_all")).
2. Reset: CSR6 cleared, CSR0 SWR, a 1 ms settle, then SWR clear and both processes stopped within 20 ms; CSR0 bus mode (little-endian, DSL 0, bursts of 8 longwords), CSR7 0, CSR5 cleared ([`userland/capsule_driver_tulip/src/init/reset.rs:35-51`](src/init/reset.rs#L35-L51 "RESET_WAIT_MS"), [`userland/capsule_driver_tulip/src/constants/csr.rs:31-33`](src/constants/csr.rs#L31-L33 "CSR0_BUS_MODE")).
3. Station address: six random bytes made locally administered, or `no entropy for station address`; the serial ROM is never read ([`userland/capsule_driver_tulip/src/init/run.rs:28-35`](src/init/run.rs#L28-L35 "station_address")).
4. Rings: every RX descriptor handed to the part, the last with end-of-ring; every TX descriptor emptied ([`userland/capsule_driver_tulip/src/queue/rx_prime.rs:30-33`](src/queue/rx_prime.rs#L30-L33 "RDES1_RER"), [`userland/capsule_driver_tulip/src/init/run.rs:36-37`](src/init/run.rs#L36-L37 "prime")).
5. Start: CSR3 and CSR4 the ring addresses; a 192-byte setup frame posted with SET through the transmit process alone (CSR6 ST), taken within 20 ms; then CSR6 ST and SR, and both processes running within 20 ms ([`userland/capsule_driver_tulip/src/init/start.rs:32-50`](src/init/start.rs#L32-L50 "SETUP_WAIT_MS")).

The setup frame loads the perfect filter: entry 0 the station address, entry 1 broadcast, the other 14 the station address again, so no other address is received ([`userland/capsule_driver_tulip/src/init/setup_frame.rs:28-38`](src/init/setup_frame.rs#L28-L38 "BROADCAST")); CSR6 sets neither promiscuous nor pass-all-multicast ([`userland/capsule_driver_tulip/src/constants/csr.rs:43-47`](src/constants/csr.rs#L43-L47 "CSR6_ST")).
The waits spin on the uptime clock rather than sleep ([`userland/capsule_driver_tulip/src/init/hold.rs:23-27`](src/init/hold.rs#L23-L27 "spin_loop")).
A working attempt logs `driver.tulip: up, 1011:<device> csr5=<value>` ([`userland/capsule_driver_tulip/src/report/up.rs:23-27`](src/report/up.rs#L23-L27 "csr5=")).

## Receive path

A descriptor is taken only once the part cleared OWN; its head then moves on ([`userland/capsule_driver_tulip/src/queue/rx_consume.rs:43-51`](src/queue/rx_consume.rs#L43-L51 "OWN")).
The length is the RDES0 frame length less the 4-byte FCS; a descriptor with the error summary set, without both first and last marks, or with a length under 14 or over 1514 bytes yields 0 and is dropped ([`userland/capsule_driver_tulip/src/queue/rx_consume.rs:58-66`](src/queue/rx_consume.rs#L58-L66 "frame_len")).
A slot goes back with OWN stored last after a release fence, followed by a receive poll demand on CSR2, which wakes a process suspended for want of descriptors ([`userland/capsule_driver_tulip/src/queue/rx_prime.rs:40-59`](src/queue/rx_prime.rs#L40-L59 "rx_poll")).
A batch makes at most one pass over the ring and stops before the next full frame would pass the byte limit ([`userland/capsule_driver_tulip/src/server/handlers/rx_fill.rs:38-55`](src/server/handlers/rx_fill.rs#L38-L55 "BATCH_MAX_BYTES")).

## Transmit path

The handler checks the length, reclaims every descriptor the part let go, and refuses with `E_AGAIN` when one more post would land on one it owns ([`userland/capsule_driver_tulip/src/queue/tx_reclaim.rs:39-47`](src/queue/tx_reclaim.rs#L39-L47 "full")).
The frame is copied into its slot and zero-padded to 60 bytes in the buffer, since not every model of the part pads ([`userland/capsule_driver_tulip/src/server/handlers/tx_stage.rs:24-29`](src/server/handlers/tx_stage.rs#L24-L29 "MIN_WIRE_FRAME"), [`userland/capsule_driver_tulip/src/constants/frame.rs:27-30`](src/constants/frame.rs#L27-L30 "MIN_WIRE_FRAME")).
The descriptor gets its size with first and last segment marks and end-of-ring on the last slot, then OWN last ([`userland/capsule_driver_tulip/src/queue/tx_post.rs:33-35`](src/queue/tx_post.rs#L33-L35 "TDES1_TER"), [`userland/capsule_driver_tulip/src/queue/tx_post.rs:59-78`](src/queue/tx_post.rs#L59-L78 "post_with")), and a transmit poll demand on CSR1 tells the part to look now ([`userland/capsule_driver_tulip/src/server/handlers/tx_packet.rs:41-42`](src/server/handlers/tx_packet.rs#L41-L42 "tx_poll")).

## Link handling

Neither emulated part has a PHY to ask, so the link is reported up while both processes run, read from CSR5 on every `OP_LINK_STATUS` ([`userland/capsule_driver_tulip/src/server/handlers/link_status.rs:17-20`](src/server/handlers/link_status.rs#L17-L20 "PHY")); a change logs one `driver.tulip: link up` or `driver.tulip: link down` line ([`userland/capsule_driver_tulip/src/report/link.rs:27-31`](src/report/link.rs#L27-L31 "LINK_SEEN")). No speed or duplex is reported and no media is selected.

## Failure, retry and exit codes

A failing step returns its reason; CSR6 is cleared and SWR written before every grant goes back in reverse ([`userland/capsule_driver_tulip/src/init/finish.rs:25-32`](src/init/finish.rs#L25-L32 "release"), [`userland/capsule_driver_tulip/src/setup/driver.rs:46-53`](src/setup/driver.rs#L46-L53 "CSR0_SWR")).
No line is logged per attempt. Attempts repeat for 10 000 ms from the first ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")), sleeping 100 ms doubling to a 3 200 ms cap between them ([`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")).

Exit codes: 1 when the heap does not initialise ([`userland/capsule_driver_tulip/src/main.rs:35`](src/main.rs#L35 "EXIT_HEAP_INIT")); 2 with no 21140 or 21143, after `driver.tulip: no controller present, not started` and with nothing claimed ([`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT"), [`userland/libc/src/bringup/say.rs:23`](../libc/src/bringup/say.rs#L23 "no controller present")); 6 when every attempt failed, after one line naming the last reason ([`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/say.rs:27`](../libc/src/bringup/say.rs#L27 "bring-up failed")).
Driver lines are one `mk_debug` write of at most 64 bytes ([`userland/capsule_driver_tulip/src/report/line.rs:23`](src/report/line.rs#L23 "buf")).

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, multicast group filtering, interrupts, media selection, SROM or MII access, `OP_STATS`, or the 21040/21041.

## Verification

- Proofs: [`userland/tulip_proofs`](../tulip_proofs/README.md) mounts the driver files by path and replaces only the longword window, with a model of the part after the 21x4x manuals and the QEMU tulip ([`userland/tulip_proofs/src/lib.rs:17-20`](../tulip_proofs/src/lib.rs#L17-L20 "21x4x")): the rings and perfect filter at bring-up, the PCI command write, DMA32 and direction grants, receive with the FCS cut and a full ring refilled after a poll demand, transmit padding and end-of-ring wrap, batches, and refusals that stop the part before grants go back. Run: `cd userland/tulip_proofs && cargo test --release`.
- QEMU: the 0.9.3 release evidence records a QEMU `tulip` boot with `driver.tulip: up, 1011:0019 csr5=f0660004`, `link up` and a DHCP lease through net.core ([evidence](../../docs/release-evidence/0.9.3/drivers/tulip/README.md)). Nothing in the tree records a Hyper-V run.
