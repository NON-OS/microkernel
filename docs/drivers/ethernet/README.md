# Ethernet drivers

NONOS carries wired traffic through one driver [capsule](../../overview/glossary-boot-root-record.md#capsule) per card family; this page lists every Ethernet driver in the tree, says which ones are in the image, and describes the receive fault that stopped the three PCI drivers in the image and what `net.core` now does in its place. [How a frame travels](frame-path.md) and [which image carries which driver, with the tests](images-and-tests.md) have their own pages.

## Drivers at a glance

The states are those of the [support matrix](../../hardware/MATRIX.md#how-to-read-it):

- Works: the image carries the whole path for the card.
- Partial: part of the path is there; the row says what is missing.
- Not supported: no driver in the image.

| Family | PCI or USB ids | Capsule | In the image | State | Page |
|---|---|---|---|---|---|
| Intel 8254x (e1000) | 28 ids, vendor 8086 | `driver.e1000_0` | yes | Works on QEMU: a DHCP lease read in batches ([evidence](../../release-evidence/0.9.3/drivers/e1000/README.md)); no hardware report | [intel.md](intel.md) |
| Intel 82574, 82583, I217, I218, I219 (e1000e) | 64 ids, vendor 8086 | `driver.e1000e_0` | yes | Works on QEMU: a DHCP lease read in batches ([evidence](../../release-evidence/0.9.3/drivers/e1000e/README.md)); no hardware report | [intel-e1000e.md](intel-e1000e.md) |
| Intel I225, I226 (igc) | 16 ids, vendor 8086 | `driver.igc_0` | yes | Partial: host-tested; QEMU has no model of the part |
| Intel I210, I211, I350 and kin (igb) | vendor 8086, 8086:10c9 among them | `driver.igb_0` | yes | Works on QEMU: a DHCP lease read in batches ([evidence](../../release-evidence/0.9.3/drivers/igb/README.md)); no hardware report | [matrix](../../hardware/matrix-ethernet.md) | [intel-igc.md](intel-igc.md) |
| Realtek RTL8139 | 10ec:8139 | `driver.rtl8139_0` | yes | Works on QEMU: a DHCP lease read in batches ([evidence](../../release-evidence/0.9.3/drivers/rtl8139/README.md)); no hardware report | [realtek.md](realtek.md) |
| Realtek RTL8169, RTL8168, RTL8111, RTL810x, RTL8125 | 10 ids, vendor 10ec | `driver.rtl8169_0` | yes | Partial: host-tested; QEMU has no model of these chips | [realtek-rtl8169.md](realtek-rtl8169.md) |
| Realtek RTL8126A, RTL8127A | 10ec:8126, 10ec:8127 | none | no | Not supported: left out of the id table | [realtek-rtl8169.md](realtek-rtl8169.md) |
| virtio network device | 1af4:1000, 1af4:1041 | `driver.virtio_net0` | yes | Works: the QEMU run targets attach it | this page |
| AMD PCnet, VMware vmxnet3, DEC Tulip (virtual machines) | 1022:2000, 15ad:07b0, 1011:0009, 1011:0019 | `driver.pcnet0`, `driver.vmxnet3_0`, `driver.tulip0` | yes | Works on QEMU: each took a DHCP lease ([evidence](../../release-evidence/0.9.3/drivers/)) | [matrix](../../hardware/matrix-ethernet.md) |
| USB CDC-ECM, CDC-NCM, RNDIS | USB class | three capsules | yes | Partial: started where a USB host is; not booted on an adapter | [usb-net.md](usb-net.md) |
| ASIX AX88179, AX88178A and rebrands | 13 USB ids, 0b95:1790 among them | `driver.ax88179_0` | held | Not in Standard: held from Standard the project decides whether Linux-derived register programming may ship; host-proven, not booted | [usb-net.md](usb-net.md#asix-ax88179) |
| Realtek RTL8153, RTL8153B (USB) | 0bda:8153 and 15 rebrands | `driver.rtl8153_0` | held | Not in Standard: held from Standard the project decides whether Linux-derived register programming may ship; host-proven, not booted | [usb-net.md](usb-net.md) |

No Ethernet driver has a hardware report on 2026-12-20. On QEMU the e1000, e1000e, igb, RTL8139, PCnet, vmxnet3 and Tulip drivers each got a DHCP lease through their card ([the runs](../../release-evidence/0.9.3/drivers/)), and `net.core` takes received frames from the e1000, RTL8139 and RTL8169 drivers in batches with operation 6, past [the receive fault](#the-receive-fault). For a machine that needs a network now, read [what to use instead](../wifi/not-supported.md#what-to-use-instead).

## The receive fault

In 0.9.2 the e1000, e1000e, igc, RTL8139 and RTL8169 drivers numbered operation 6 for a register snapshot and answered it with status 0 and twelve register words. `net.core` sends operation 6 with no body as its receive-batch probe on its first poll of a newly bound card, and took any status 0 reply as a yes. Read as a batch, the frame count of a snapshot never matches its body, so each one was dropped with `[NET-CORE] rx batch unreadable, dropped` ([`userland/capsule_net_core/src/device/rx_batch.rs:65-70`](../../../userland/capsule_net_core/src/device/rx_batch.rs#L65-L70 "batch_frames"), `batch_frames`): a card read that way received nothing, and DHCP got no lease through it.

Fixed from both sides:

- `net.core` takes only an empty batch, a status 0 reply whose body is a zero count word, as the yes of the probe ([`userland/capsule_net_core/src/device/batch_served.rs:29-31`](../../../userland/capsule_net_core/src/device/batch_served.rs#L29-L31 "served"), `served`). Any other answer leaves the card on operation 5, one frame per call, as the Wi-Fi drivers are read ([`userland/capsule_net_core/src/device/receive.rs:25-35`](../../../userland/capsule_net_core/src/device/receive.rs#L25-L35 "receive"), `receive`).
- The snapshot moved to operation 7 in the five PCI capsules and in the RTL8139 and RTL8169 clients of the kernel ([`userland/capsule_driver_e1000/src/protocol/ops.rs:32`](../../../userland/capsule_driver_e1000/src/protocol/ops.rs#L32 "OP_STATS"), `OP_STATS`). The USB core keeps its counters at 7 too and answers operation 6 with `E_INVAL` ([`userland/nonos_usbnet/src/nnet/wire.rs:41`](../../../userland/nonos_usbnet/src/nnet/wire.rs#L41 "OP_STATS"), `OP_STATS`).
- e1000, e1000e, igb, igc, RTL8139 and RTL8169 serve operation 6 as virtio-net does: an empty request answers an empty batch, and a numbered batch is kept until the caller asks for the next number, so a reply that comes late is not lost ([`userland/capsule_driver_e1000/src/server/handlers/rx_batch.rs:41`](../../../userland/capsule_driver_e1000/src/server/handlers/rx_batch.rs#L41 "handle"), `handle`). e1000 takes every completed descriptor in one pass of the ring ([`userland/capsule_driver_e1000/src/queue/rx_batch.rs:38`](../../../userland/capsule_driver_e1000/src/queue/rx_batch.rs#L38 "take_batch"), `take_batch`); the Realtek drivers call their receive routine up to the batch limit ([`userland/capsule_driver_rtl8139/src/rx/batch.rs:40`](../../../userland/capsule_driver_rtl8139/src/rx/batch.rs#L40 "gather"), `gather`). A receive error after some frames ends the batch and is answered with `E_IO` on the next number.

Booted on 27 October 2026: The QEMU e1000, e1000e, igb, rtl8139, pcnet, vmxnet3 and tulip models each got a DHCP lease through their driver with net.core reading them in batches ([evidence](../../release-evidence/0.9.3/drivers/), one folder per card, with the lane command and the serial log). QEMU has no RTL8169 model: the RTL8111/8168 and RTL8125 fix is proven on the host and waits for a real board.

What a boot must show to say a card receives: the link line of the driver itself (`igb: link up 1000 full`, for one), then the one line of `net.dhcp.client` for the lease it bound, `[DHCP] lease 10.0.2.15/24 gw 10.0.2.2 from 10.0.2.2` over the QEMU user net (`userland/capsule_net_dhcp/src/dora/lease_line.rs`, `lease_line`). A lease binds only once the offer of the server and its ack came in through the card, so the line is the receive path seen end to end. Each card is booted alone, with no virtio-net beside it, through `nix run .#qemu -- --lane nic=igb` (or `nic=e1000`, `nic=e1000e`, `nic=rtl8139`; QEMU has no RTL8169 model), plain and with `--lane iommu=intel`.

## Behaviour every PCI driver shares

- The kernel starts the driver of a wired card only when the PCI inventory of the boot found one of the ids that driver takes; otherwise the boot log says `no controller present, not spawned` for it (`src/userspace/init/spawn_plan/device_present.rs`, `present`; the spawns in `drivers_nic.rs` and `drivers_nic/`). The id tables of the inventory are the drivers' own, held equal by `each_table_is_its_capsules` (`userland/kernel_proofs/src/inventory_ids/table_tests.rs`). A driver started for a chip it then cannot find exits with `EXIT_ABSENT` (2) and claims nothing (`userland/libc/src/bringup/policy.rs`, `EXIT_ABSENT`).
- A chip that is present but fails bring-up is tried 7 times, with a sleep starting at 100 ms and doubling up to 3.2 s, then the driver exits with `EXIT_GAVE_UP` (6) ([`userland/libc/src/bringup/policy.rs:34-45`](../../../userland/libc/src/bringup/policy.rs#L34-L45 "EXIT_GAVE_UP"), `BRINGUP_ATTEMPTS`, `EXIT_GAVE_UP`).
- No PCI Ethernet driver binds an interrupt: they all poll, and none of their masks holds Irq (`userland/capsule_driver_e1000/src/setup/sequence.rs:24-27`, `IMS`).
- Each draws a new locally administered station address every boot instead of the address burned into the card, and fails closed without randomness (`userland/capsule_driver_e1000/src/init/station_address.rs:22-31`, `draw`).
- When the bound link goes down and comes back, `net.core` asks DHCP for the lease again ([`userland/capsule_net_core/src/iface/relink.rs:42-49`](../../../userland/capsule_net_core/src/iface/relink.rs#L42-L49 "Returned"), `Change::Returned`).

The USB drivers draw theirs too, once a run before the first bind, and hand the same address to a device bound again after a loss; see [USB networking](usb-net.md).

## virtio-net in a virtual machine

The virtio driver takes vendor 0x1AF4 with the transitional device 0x1000 or the modern device 0x1041 ([`userland/capsule_driver_virtio_net/src/constants/pci.rs:22`](../../../userland/capsule_driver_virtio_net/src/constants/pci.rs#L22 "VIRTIO_NET_MODERN"), `VIRTIO_NET_MODERN`). A transitional device with its legacy I/O BAR is driven over port I/O; a modern-only one over the virtio 1.0 structures in a memory BAR ([`userland/capsule_driver_virtio_net/src/transport/probe.rs:28-30`](../../../userland/capsule_driver_virtio_net/src/transport/probe.rs#L28-L30 "probe"), `probe`). Its mask is 0x1B8018, which holds both Mmio and Pio, with Debug optional ([`userland/capsule_driver_virtio_net/Capsule.mk:26-29`](../../../userland/capsule_driver_virtio_net/Capsule.mk#L26-L29 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). It draws its station address like the others and never takes the one of the device ([`userland/capsule_driver_virtio_net/src/constants/pci.rs:22`](../../../userland/capsule_driver_virtio_net/src/constants/pci.rs#L22 "VIRTIO_NET_MODERN"), `draw`).

The kernel starts it only when the boot PCI scan found a virtio network device ([`src/userspace/init/spawn_plan/drivers_virtio_display/net.rs:50`](../../../src/userspace/init/spawn_plan/drivers_virtio_display/net.rs#L50 "spawn_net"), `spawn_net`). The QEMU run targets attach `virtio-net-pci` with user-mode networking, `nat` unless `QEMU_NET_MODE` says `off` or `hostfwd` ([`mk/10-qemu.mk:144-156`](../../../mk/10-qemu.mk#L144-L156 "QEMU_NET_MODE"), `QEMU_NET`). `nonos-mk-run` builds the full image and boots it that way ([`mk/40-boot-qemu.mk:10-21`](../../../mk/40-boot-qemu.mk#L10-L21 "QEMU_NET"), `QEMU_NET`):

```sh
make nonos-mk-run QEMU_NET_MODE=nat
```

Not tested in this release.

`virtio_net_proofs` passed 88 host tests on 2026-12-21.

## See also

- [How a frame travels](frame-path.md)
- [Images and tests](images-and-tests.md)
- [Intel Ethernet](intel.md), [e1000e](intel-e1000e.md) and [igc](intel-igc.md)
- [Realtek Ethernet](realtek.md) and [the RTL8169 family](realtek-rtl8169.md)
- [USB networking](usb-net.md)
- [Wi-Fi drivers](../wifi/README.md)
- [The driver model](../README.md)
- [The broker API](../broker-api.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
- [Wi-Fi and networking for users](../../using/wifi-and-networking.md)
