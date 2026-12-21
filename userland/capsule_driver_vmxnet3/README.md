# capsule_driver_vmxnet3

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/vmxnet3_capsule`) embeds and spawns it under the `nonos-capsule-driver-vmxnet3` feature ([`src/hardware/vmxnet3_capsule/embed.rs:21`](../../src/hardware/vmxnet3_capsule/embed.rs#L21 "nonos-capsule-driver-vmxnet3")), which the `microkernel-driver-vmxnet3` build turns on ([`Cargo.toml:764-768`](../../Cargo.toml#L764-L768 "nonos-capsule-driver-vmxnet3")), and net.core and net.l2 reach it through the card table ([`src/services/registry/nics.rs:56`](../../src/services/registry/nics.rs#L56 "driver.vmxnet3_0")).
`microkernel-full-gui` lists it ([`Cargo.toml:1302`](../../Cargo.toml#L1302 "nonos-capsule-driver-vmxnet3")), so the standard, server and hardened profiles carry it; the airgapped profile drops every network feature, this one among them ([`tools/nix/config.nix:54`](../../tools/nix/config.nix#L54 "nonos-capsule-driver-vmxnet3"), [`tools/nix/config.nix:140`](../../tools/nix/config.nix#L140 "networkFeatures")).
Its certificate, manifest and v5 path trailer are committed under [`nonos-data/trust/capsules`](../../nonos-data/trust/capsules).

## Role

`capsule_driver_vmxnet3` drives the VMware paravirtual network adapter (vmxnet3, PCI 15ad:07b0) in VMware Workstation, Fusion and ESXi, and QEMU `vmxnet3` ([`userland/capsule_driver_vmxnet3/src/constants/pci.rs:17-18`](src/constants/pci.rs#L17-L18 "VMXNET3_DEVICE_ID")).
It sends and receives raw Ethernet frames for the stack capsules and contains no ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing or firewall policy.

```text
net.core / net.l2
    |
    | raw frame IPC (NNET)
    v
driver.vmxnet3_0 -- shared area + queue DMA --> vmxnet3 (revision 1)
    |
    `-- polled: no interrupt is bound, intrCtrl disables all
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Devices taken and refused

A record is taken only if it is vendor `0x15AD`, device `0x07B0`, a PCI function of class `0x02` (no subclass test), with BAR0 and BAR1 both MMIO and at least 4 KiB each ([`userland/capsule_driver_vmxnet3/src/discover.rs:42-53`](src/discover.rs#L42-L53 "is_match")); the kernel classifies the same pair as `NetworkVmxnet3` ([`src/hardware/inventory/classify_network.rs:45`](../../src/hardware/inventory/classify_network.rs#L45 "NetworkVmxnet3")).
Discovery reads up to 128 records and takes the first match ([`userland/capsule_driver_vmxnet3/src/discover.rs:24-39`](src/discover.rs#L24-L39 "MAX_DEVICES")).
The device must offer revision 1 and UPT 1 in VRRS and UVRS, else the attempt fails with `revision 1 not offered`; later revisions are never selected ([`userland/capsule_driver_vmxnet3/src/init/version.rs:23-30`](src/init/version.rs#L23-L30 "revision 1 not offered"), [`userland/capsule_driver_vmxnet3/src/constants/regs.rs:34-37`](src/constants/regs.rs#L34-L37 "REV_1")).

## Spawn and authority

At boot the kernel spawns the capsule only when the inventory holds a `NetworkVmxnet3` device ([`src/userspace/init/spawn_plan/vm/nic.rs:49`](../../src/userspace/init/spawn_plan/vm/nic.rs#L49 "NetworkVmxnet3")).
It registers `driver.vmxnet3_0` on service port 4276 ([`src/hardware/vmxnet3_capsule/spawn.rs:35-36`](../../src/hardware/vmxnet3_capsule/spawn.rs#L35-L36 "SERVICE_PORT")) and asks for IPC, Memory, Driver, DeviceEnum, Mmio and Dma, plus Debug where the build has serial debug ([`src/hardware/vmxnet3_capsule/spawn.rs:57-63`](../../src/hardware/vmxnet3_capsule/spawn.rs#L57-L63 "requested_caps")); the manifest states the same set as `0xB8018` ([`userland/capsule_driver_vmxnet3/Capsule.mk:21`](Capsule.mk#L21 "CAPSULE_REQUIRED_CAPS")) and Debug `0x100` as optional ([`userland/capsule_driver_vmxnet3/Capsule.mk:25`](Capsule.mk#L25 "CAPSULE_OPTIONAL_CAPS")).

## What it owns

| Resource | Size and source |
|---|---|
| Device claim; one PCI Command write of Memory Space, Bus Master and INTx Disable | [`userland/capsule_driver_vmxnet3/src/setup/pci.rs:30-31`](src/setup/pci.rs#L30-L31 "COMMAND_BITS") |
| BAR0 pass-through page (IMR, TXPROD `0x600`, RXPROD `0x800`, RXPROD2 `0xA00`) and BAR1 device page (VRRS, UVRS, DSAL, DSAH, CMD, MACL, MACH), 4 KiB each, 32-bit access | [`userland/capsule_driver_vmxnet3/src/constants/pci.rs:19-25`](src/constants/pci.rs#L19-L25 "PT_BYTES"), [`userland/capsule_driver_vmxnet3/src/constants/regs.rs:20-32`](src/constants/regs.rs#L20-L32 "RXPROD2") |
| One coherent 12 KiB control grant: DriverShared at 0, queue table at `0x800`, rings from `0xA00`, transmit data ring at `0x2000` | [`userland/capsule_driver_vmxnet3/src/constants/layout.rs:24-35`](src/constants/layout.rs#L24-L35 "CONTROL_BYTES") |
| TX ring 32 and TX completion ring 32; RX ring 0 32, RX ring 1 32 (handed over empty), RX completion ring 64; 16-byte descriptors | [`userland/capsule_driver_vmxnet3/src/constants/ring.rs:19-26`](src/constants/ring.rs#L19-L26 "RX_COMP") |
| RX pool and TX pool of 32 buffers of 2048 bytes each | [`userland/capsule_driver_vmxnet3/src/constants/ring.rs:30-32`](src/constants/ring.rs#L30-L32 "BUFFER_LEN") |
| Interrupts: none bound; IMR masks interrupt 0 and intrCtrl disables all | [`userland/capsule_driver_vmxnet3/src/setup/sequence.rs:19-20`](src/setup/sequence.rs#L19-L20 "No interrupt is bound"), [`userland/capsule_driver_vmxnet3/src/regs/doorbell.rs:23-28`](src/regs/doorbell.rs#L23-L28 "IMR") |

The device takes 64-bit addresses, so grants may land anywhere ([`userland/capsule_driver_vmxnet3/src/setup/grant.rs:17-18`](src/setup/grant.rs#L17-L18 "64-bit")).
A failing setup step gives back every earlier grant in reverse ([`userland/capsule_driver_vmxnet3/src/setup/dma.rs:34-49`](src/setup/dma.rs#L34-L49 "rollback"), [`userland/capsule_driver_vmxnet3/src/setup/mmio.rs:31-41`](src/setup/mmio.rs#L31-L41 "mk_device_release")).

## IPC protocol

Requests arrive on inbox 0 and each reply goes to the sending capsule ([`userland/capsule_driver_vmxnet3/src/server/runner.rs:40`](src/server/runner.rs#L40 "ipc_recv_from"), [`userland/capsule_driver_vmxnet3/src/server/error.rs:23-24`](src/server/error.rs#L23-L24 "ipc_reply")).
The header is 20 bytes with magic `NNET` (`0x4E4E4554`) and version 1 ([`userland/capsule_driver_vmxnet3/src/protocol/header.rs:18-21`](src/protocol/header.rs#L18-L21 "MAGIC")); a reply echoes op, flags and request ID, then a 4-byte status ([`userland/capsule_driver_vmxnet3/src/protocol/encode.rs:22-29`](src/protocol/encode.rs#L22-L29 "encode_response_header")).
A header that does not decode gets `-22` (`E_INVAL`), a `payload_len` that disagrees with the bytes received gets `-90` (`E_MSGSIZE`), and an unknown op, `OP_STATS` (7) among them, gets `E_INVAL` ([`userland/capsule_driver_vmxnet3/src/server/runner.rs:45-62`](src/server/runner.rs#L45-L62 "E_MSGSIZE")).

| Op | Reply | Errors |
|---|---|---|
| 1 `OP_HEALTHCHECK` | status 0 after GET_QUEUE_STATUS shows neither queue stopped | `-5` (`E_IO`) when a queue status byte is set or the event cause word holds queue error bits ([`userland/capsule_driver_vmxnet3/src/server/handlers/health.rs:27-30`](src/server/handlers/health.rs#L27-L30 "GET_QUEUE_STATUS"), [`userland/capsule_driver_vmxnet3/src/shared/status.rs:30-39`](src/shared/status.rs#L30-L39 "ECR_QUEUE_ERRORS")) |
| 2 `OP_LINK_STATUS` | 1 byte, `1` when GET_LINK bit 0 is set ([`userland/capsule_driver_vmxnet3/src/server/handlers/link_status.rs:28-35`](src/server/handlers/link_status.rs#L28-L35 "LINK_UP")) | none |
| 3 `OP_MAC_ADDRESS` | the 6-byte drawn address ([`userland/capsule_driver_vmxnet3/src/server/handlers/mac_address.rs:32`](src/server/handlers/mac_address.rs#L32 "driver.mac")) | none |
| 4 `OP_TX_PACKET` | status 0 once queued | `E_INVAL` outside 14 to 1514 bytes, `-11` (`E_AGAIN`) when the ring is full ([`userland/capsule_driver_vmxnet3/src/server/handlers/tx_packet.rs:29-35`](src/server/handlers/tx_packet.rs#L29-L35 "E_AGAIN")) |
| 5 `OP_RX_PACKET` | `u32` length, then the frame | `E_AGAIN` when no whole frame is waiting ([`userland/capsule_driver_vmxnet3/src/server/handlers/rx_packet.rs:30-55`](src/server/handlers/rx_packet.rs#L30-L55 "E_AGAIN")) |
| 6 `OP_RX_BATCH` | `u32` count, then `u32` length and frame each | `E_INVAL` for a body of 1 to 3 bytes, `E_AGAIN` when empty ([`userland/capsule_driver_vmxnet3/src/server/handlers/rx_batch.rs:47-62`](src/server/handlers/rx_batch.rs#L47-L62 "E_AGAIN")) |

Op numbers: [`userland/capsule_driver_vmxnet3/src/protocol/ops.rs:19-27`](src/protocol/ops.rs#L19-L27 "OP_RX_BATCH"); status values: [`userland/capsule_driver_vmxnet3/src/protocol/errno.rs:20-23`](src/protocol/errno.rs#L20-L23 "E_MSGSIZE"). An empty `OP_RX_BATCH` body gets an empty batch; otherwise its first 4 bytes are a sequence number, and the same sender asking the same number again gets the kept batch resent ([`userland/capsule_driver_vmxnet3/src/server/handlers/rx_batch.rs:53-55`](src/server/handlers/rx_batch.rs#L53-L55 "k.seq == seq")); a batch holds at most 24 frames and 64 KiB ([`userland/capsule_driver_vmxnet3/src/protocol/limits.rs:27-30`](src/protocol/limits.rs#L27-L30 "BATCH_MAX_FRAMES")).

## Bring-up order

1. Setup: claim, PCI Command, BAR0 and BAR1 maps, then the control grant, RX pool and TX pool grants ([`userland/capsule_driver_vmxnet3/src/setup/sequence.rs:32-35`](src/setup/sequence.rs#L32-L35 "map_all")).
2. Revision: VRRS and UVRS read, then revision 1 written to both ([`userland/capsule_driver_vmxnet3/src/regs/device.rs:39-52`](src/regs/device.rs#L39-L52 "select")).
3. RESET_DEV (`0xCAFE0002`), dropping whatever an earlier instance left active ([`userland/capsule_driver_vmxnet3/src/init/run.rs:29-30`](src/init/run.rs#L29-L30 "RESET_DEV")).
4. Station address: six random bytes made locally administered, or `no entropy for station address`; GET_PERM_MAC is never asked ([`userland/capsule_driver_vmxnet3/src/init/run.rs:31-36`](src/init/run.rs#L31-L36 "GET_PERM_MAC"), [`userland/capsule_driver_vmxnet3/src/init/station_address.rs:24-31`](src/init/station_address.rs#L24-L31 "random_fill")).
5. Rings: TX rings cleared; RX rings cleared and 31 of the 32 ring 0 descriptors handed over ([`userland/capsule_driver_vmxnet3/src/queue/rx_post.rs:57-76`](src/queue/rx_post.rs#L57-L76 "RX_RING - 1")).
6. Shared area: the control grant cleared up to the rings, then DriverShared (magic `0xBABEFEE1`, one TX and one RX queue, MTU 1500, no offload features, unicast and broadcast filter, VLAN 0 only) and both queue descriptors, then a release fence ([`userland/capsule_driver_vmxnet3/src/init/shared_area.rs:28-52`](src/init/shared_area.rs#L28-L52 "write_shared"), [`userland/capsule_driver_vmxnet3/src/shared/driver_shared.rs:46-67`](src/shared/driver_shared.rs#L46-L67 "REV1_MAGIC")).
7. Activate: MACL and MACH, DSAL and DSAH, then ACTIVATE_DEV must answer 0, else DSAL and DSAH are cleared and the attempt fails with `device refused activation`; IMR is then masked ([`userland/capsule_driver_vmxnet3/src/init/activate.rs:28-37`](src/init/activate.rs#L28-L37 "device refused activation")).
8. RXPROD written, then UPDATE_RX_MODE, UPDATE_VLAN_FILTERS and UPDATE_MAC_FILTERS ([`userland/capsule_driver_vmxnet3/src/init/run.rs:42-43`](src/init/run.rs#L42-L43 "apply_filter"), [`userland/capsule_driver_vmxnet3/src/init/activate.rs:41-45`](src/init/activate.rs#L41-L45 "UPDATE_RX_MODE")).

A working attempt logs `driver.vmxnet3: up, link up <n> Mb/s` or `driver.vmxnet3: up, link down` from GET_LINK ([`userland/capsule_driver_vmxnet3/src/report/up.rs:22-32`](src/report/up.rs#L22-L32 "Mb/s")).

## Receive path

A completion belongs to the driver once its generation bit matches that of the ring; the index wraps at 64 and flips the generation ([`userland/capsule_driver_vmxnet3/src/queue/rx_consume.rs:43-64`](src/queue/rx_consume.rs#L43-L64 "comp_gen")).
A completion for another queue or for any slot but the one after the descriptor held back is stray and posts nothing; one without both SOP and EOP, with ERR, or with a length under 14 or over 1514 bytes is dropped and its slot reposted ([`userland/capsule_driver_vmxnet3/src/queue/rx_consume.rs:68-80`](src/queue/rx_consume.rs#L68-L80 "Stray"), [`userland/capsule_driver_vmxnet3/src/constants/frame.rs:25-26`](src/constants/frame.rs#L25-L26 "MAX_ETHERNET_FRAME")).
A slot goes back with its address first and the word with the generation bit last, after a release fence ([`userland/capsule_driver_vmxnet3/src/queue/rx_post.rs:31-52`](src/queue/rx_post.rs#L31-L52 "RXD_GEN_SHIFT")).
A batch makes at most one pass of 64 completions, stops before the next full frame would pass the byte limit, and writes RXPROD even when only dropped slots came back ([`userland/capsule_driver_vmxnet3/src/server/handlers/rx_fill.rs:37-41`](src/server/handlers/rx_fill.rs#L37-L41 "BATCH_MAX_BYTES"), [`userland/capsule_driver_vmxnet3/src/server/handlers/rx_batch.rs:56-58`](src/server/handlers/rx_batch.rs#L56-L58 "rx_prod")).

## Transmit path

The handler checks the length, reclaims up to 32 completions (each frees every slot up to the index it names), and refuses with `E_AGAIN` when one more post would reach the oldest uncompleted slot ([`userland/capsule_driver_vmxnet3/src/queue/tx_reclaim.rs:28-55`](src/queue/tx_reclaim.rs#L28-L55 "full")).
The frame is copied into its 2048-byte slot and zero-padded to 60 bytes ([`userland/capsule_driver_vmxnet3/src/server/handlers/tx_stage.rs:24-29`](src/server/handlers/tx_stage.rs#L24-L29 "MIN_WIRE_FRAME"), [`userland/capsule_driver_vmxnet3/src/constants/frame.rs:27-29`](src/constants/frame.rs#L27-L29 "MIN_WIRE_FRAME")).
The descriptor gets its address and EOP with a completion request, then the length with the generation bit last ([`userland/capsule_driver_vmxnet3/src/queue/tx_post.rs:46-68`](src/queue/tx_post.rs#L46-L68 "TXD_CQ")), and TXPROD takes the new fill index ([`userland/capsule_driver_vmxnet3/src/server/handlers/tx_packet.rs:41-42`](src/server/handlers/tx_packet.rs#L41-L42 "tx_prod")). The transmit data ring exists because revision 1 requires it; frames never go through it ([`userland/capsule_driver_vmxnet3/src/constants/ring.rs:27-29`](src/constants/ring.rs#L27-L29 "TX_DATA_DESC")).

## Link handling

Every `OP_LINK_STATUS` issues GET_LINK; bit 0 is the link and the upper 16 bits the speed in Mb/s ([`userland/capsule_driver_vmxnet3/src/constants/cmd.rs:28-29`](src/constants/cmd.rs#L28-L29 "LINK_UP")). A change logs one `driver.vmxnet3: link up` or `driver.vmxnet3: link down` line ([`userland/capsule_driver_vmxnet3/src/report/link.rs:30-36`](src/report/link.rs#L30-L36 "LINK_SEEN")). The speed appears only in the bring-up line; no duplex is reported.

## Failure, retry and exit codes

A failing step returns its reason; the device gets QUIESCE_DEV, RESET_DEV and a cleared shared address before every grant goes back in reverse ([`userland/capsule_driver_vmxnet3/src/init/finish.rs:25-32`](src/init/finish.rs#L25-L32 "release"), [`userland/capsule_driver_vmxnet3/src/setup/driver.rs:48-58`](src/setup/driver.rs#L48-L58 "QUIESCE_DEV")).
No line is logged per attempt. Attempts repeat for 10 000 ms from the first ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")), sleeping 100 ms doubling to a 3 200 ms cap between them ([`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")).

Exit codes: 1 when the heap does not initialise ([`userland/capsule_driver_vmxnet3/src/main.rs:36`](src/main.rs#L36 "EXIT_HEAP_INIT")); 2 with no vmxnet3, after `driver.vmxnet3: no controller present, not started` and with nothing claimed ([`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT"), [`userland/libc/src/bringup/say.rs:23`](../libc/src/bringup/say.rs#L23 "no controller present")); 6 when every attempt failed, after one line naming the last reason ([`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/say.rs:27`](../libc/src/bringup/say.rs#L27 "bring-up failed")).
Driver lines are one `mk_debug` write of at most 64 bytes ([`userland/capsule_driver_vmxnet3/src/report/line.rs:23`](src/report/line.rs#L23 "buf")).

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, multicast, VLAN tagging, offloads, multiple queues, interrupts, `OP_STATS`, or revisions after 1.

## Verification

- Build: `make -B nonos-mk-driver-vmxnet3`
- Proofs: [`userland/vmxnet3_proofs`](../vmxnet3_proofs/README.md) includes the driver files by path and replaces only the 32-bit register window, with a model of the device after vmxnet3_defs.h and QEMU vmxnet3 ([`userland/vmxnet3_proofs/src/lib.rs:17-20`](../vmxnet3_proofs/src/lib.rs#L17-L20 "vmxnet3_defs.h")): bring-up order, the PCI command write, direction grants, the shared area byte by byte, health reads, receive with stray and dropped completions across generation flips, transmit padding and reclaim, batches, and refusals that quiesce and reset before grants go back. Run: `cd userland/vmxnet3_proofs && cargo test --release`.
- Static gate: `bash nonos-ci/run-static-checks.sh`
- QEMU: the 0.9.3 release evidence records a QEMU `vmxnet3` boot with `driver.vmxnet3: up, link up 1000 Mb/s`, `link up` and a DHCP lease through net.core ([evidence](../../docs/release-evidence/0.9.3/drivers/vmxnet3/README.md)). No run under VMware is recorded.
