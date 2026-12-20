# USB and the xHCI host controller

How NONOS drives USB: one xHCI capsule owns every USB controller, and class capsules above it bind keyboards, mice and disks.

## What is supported

| Hardware | Matched by | Capsule | State |
|---|---|---|---|
| xHCI host controller, USB 2 and USB 3 ports | PCI class 0Ch, subclass 03h, prog-if 30h | `driver.xhci0` | Written and tested on the host; boot evidence pending |
| Intel Thunderbolt and USB4 xHCI controllers | 15 Intel device ids | `driver.xhci0` | Written and tested on the host, after the controller of the chipset, best effort |
| EHCI, OHCI and UHCI host controllers | prog-if 20h, 10h and 00h | `driver.ehci0`, `driver.ohci0`, `driver.uhci0` | Written and tested on the host; in the Standard image since 0.9.4 ([`Cargo.toml:1293-1295`](../../../Cargo.toml#L1293-1295 "nonos-capsule-driver-uhci")), with no boot on a controller recorded. EHCI hands full- and low-speed devices to its companions. |
| Keyboards and mice in boot protocol | interface class 03h | `driver.usb_hid0` | Written and tested on the host, on root ports. See [USB keyboards and mice](hid.md). |
| USB sticks and disks, Bulk-Only | interface class 08h | `driver.usb_msc0` | Written and tested on the host, on root ports. See [USB mass storage](../storage/usb-mass-storage.md). |
| Hubs | interface class 09h | `driver.usb_hub0`, over `nonos_usb_hub` | In the Standard image: hubs on every host (xHCI, EHCI with TTs, UHCI and OHCI behind full-speed hubs); each device behind one is listed as a virtual port every class driver claims as a root port. Proven on models only. See [USB hubs](hubs.md). |
| USB network adapters | per adapter | none in the image | Not supported: not in the image. See [USB network adapters](../ethernet/usb-net.md). |
| Speakers and headsets (USB Audio Class) | interface class 01h | `driver.usb_audio0` | Written and tested on the host; in the Standard image ([`Cargo.toml:1297`](../../../Cargo.toml#L1297 "nonos-capsule-driver-usb-audio")), with no boot of it recorded. See [Audio](../audio-limits.md#usb-speakers-and-headsets). |
| Cameras (USB Video Class) | interface class 0Eh | `driver.uvc0` | Written and tested on the host; built only by its own profile ([`Cargo.toml:884`](../../../Cargo.toml#L884 "microkernel-driver-uvc")), so no shipped image carries it. A frame may take at most a quarter of the driver 16 MiB heap (4 MiB, `frame_cap` in `userland/nonos_uvc/src/bound.rs`), since it keeps two: 1080p YUY2 fits, and a larger frame size (4K) is refused at negotiation with a log line. A stream starts only after the compositor has answered that its capture indicator is shown, and one whose client dies is stopped, and its indicator taken down, within a second. |

## How the pieces fit

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    HC[xHCI controller] --- X[driver.xhci0]
    X --- H[driver.usb_hid0]
    X --- M[driver.usb_msc0]
    H --> Ring[kernel input ring]
    Ring --> R[input_router]
    M --> B[kernel block layer]
```

`driver.xhci0` owns the xHCI controllers: their registers, rings and DMA. It knows nothing of keyboards or disks. The class [capsules](../../overview/glossary-boot-root-record.md#capsule) `driver.usb_hid0` and `driver.usb_msc0` read descriptors and run transfers through it. Its service is a [held endpoint](../../overview/glossary-hardware-broker.md#held-endpoint): the kernel lets only those two send to it, because the controller carries raw transfers to every device behind it ([`src/services/registry/held_table.rs:30-32`](../../../src/services/registry/held_table.rs#L30-L32 "HELD"), `driver.xhci0`). Keyboard and mouse events go to the kernel input ring and from there to `input_router`; disk sectors go to the kernel block layer.

## Finding controllers

`driver.xhci0` takes every PCI function of class 0Ch, subclass 03h, prog-if 30h with a memory BAR0 ([`userland/capsule_driver_xhci/src/discover/find.rs:70-75`](../../../userland/capsule_driver_xhci/src/discover/find.rs#L70-L75 "raw_xhci"), `raw_xhci`). The chipset controller comes first, ahead of the 15 Intel Thunderbolt and USB4 controllers, whose ports are the Type-C ones only ([`userland/capsule_driver_xhci/src/discover/thunderbolt.rs:22-29`](../../../userland/capsule_driver_xhci/src/discover/thunderbolt.rs#L22-L29 "INTEL_THUNDERBOLT_XHCI"), `INTEL_THUNDERBOLT_XHCI`). Discovery reads at most 64 device records ([`userland/capsule_driver_xhci/src/discover/find.rs:31`](../../../userland/capsule_driver_xhci/src/discover/find.rs#L31 "MAX_DEVICES"), `MAX_DEVICES`).

The kernel starts `driver.xhci0` at every boot ([`src/userspace/init/spawn_plan/drivers_usb_hosts.rs:27-36`](../../../src/userspace/init/spawn_plan/drivers_usb_hosts.rs#L27-L36 "spawn_xhci"), `spawn_xhci`). Without a controller it exits with code 2. The first controller must come up, on the shared bring-up schedule of 7 tries; the others are best effort, so a Thunderbolt controller that is powered down leaves the chipset ports served ([`userland/capsule_driver_xhci/src/main.rs:51-65`](../../../userland/capsule_driver_xhci/src/main.rs#L51-L65 "start_driver"), `start_driver`). All controllers sit behind the one endpoint `driver.xhci0`: root ports are numbered across them, those of the first controller from 1, and slot ids belong to the capsule (`userland/capsule_driver_xhci/src/server/mux.rs:17-26`, `driver.xhci0`).

## Bring-up

For each controller ([`userland/capsule_driver_xhci/src/setup/sequence.rs:41-65`](../../../userland/capsule_driver_xhci/src/setup/sequence.rs#L41-L65 "run"), `run`):

- It claims the controller from the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker), turns on bus mastering and maps BAR0 up to 512 KiB, enough for the Intel doorbells at 0x3000 and extended capabilities near 0x8000 ([`userland/capsule_driver_xhci/src/setup/mmio_map.rs:26-38`](../../../userland/capsule_driver_xhci/src/setup/mmio_map.rs#L26-L38 "REGISTER_WINDOW_LEN"), `REGISTER_WINDOW_LEN`).
- It asks for one MSI-X vector. Every completion is decided from the event ring, and the interrupt only parks the driver between polls ([`userland/capsule_driver_xhci/src/setup/irq_bind.rs:29-40`](../../../userland/capsule_driver_xhci/src/setup/irq_bind.rs#L29-L40 "irq_bind"), `irq_bind`).
- It takes the controller from the legacy USB support of the firmware through USBLEGSUP before the reset ([`userland/capsule_driver_xhci/src/controller/bringup/legacy_handoff/handoff.rs:31-43`](../../../userland/capsule_driver_xhci/src/controller/bringup/legacy_handoff/handoff.rs#L31-L43 "legacy_handoff"), `legacy_handoff`).
- It waits for CNR to clear, halts and resets the controller, and touches nothing for 1 ms after HCRST, the wait the Linux XHCI_INTEL_HOST quirk gives Intel controllers ([`userland/capsule_driver_xhci/src/controller/bringup/reset.rs:27-42`](../../../userland/capsule_driver_xhci/src/controller/bringup/reset.rs#L27-L42 "POST_HCRST_MS"), `POST_HCRST_MS`).
- It keeps all DMA below 4 GiB on a controller without 64-bit addressing, and refuses one with no device slots ([`userland/capsule_driver_xhci/src/controller/bringup/reset.rs:27-36`](../../../userland/capsule_driver_xhci/src/controller/bringup/reset.rs#L27-L36 "POST_HCRST_MS"), `refuse_unsupported`).
- It sets up the scratchpads, the device context array, the command ring and the event ring, starts the controller, powers every root port and runs a No-op command.

The capsule marks each step with a `[driver_xhci]` line written with `mk_debug` ([`userland/capsule_driver_xhci/src/setup/marker.rs:17-19`](../../../userland/capsule_driver_xhci/src/setup/marker.rs#L17-L19 "marker"), `marker`). The kernel grants `driver.xhci0` no Debug [capability](../../overview/glossary-boot-root-record.md#capability), so those lines do not reach the [serial console](../../overview/glossary-rollback-index.md#serial-console) in this release ([`src/hardware/xhci_capsule/spawn.rs:55-61`](../../../src/hardware/xhci_capsule/spawn.rs#L55-L61 "requested_caps"), `requested_caps`).

## USB 2 and USB 3 ports

The driver reads the Supported Protocol capabilities, so it knows each root port as USB 2 or USB 3. A chipset numbers its USB 2 and USB 3 ports as separate ranges, and the two kinds are reset differently ([`userland/capsule_driver_xhci/src/regs/cap/port_protocols.rs:29-48`](../../../userland/capsule_driver_xhci/src/regs/cap/port_protocols.rs#L29-L48 "PortProtocols"), `PortProtocols`).

Before a device is addressed, its port is ([`userland/capsule_driver_xhci/src/controller/port/action.rs:28-42`](../../../userland/capsule_driver_xhci/src/controller/port/action.rs#L28-L42 "port_action"), `port_action`):

- powered, with 20 ms for the power to settle;
- debounced: the connection must hold for 100 ms, read every 25 ms, within 1.5 s;
- reset, with a warm reset for a USB 3 link stuck in Inactive or Compliance, and the reset must finish within 1 s;
- given 50 ms to recover.

Every port is reset before it is addressed, a USB 3 port that is already enabled included, because another class driver may have addressed and released the device on it ([`userland/capsule_driver_xhci/src/controller/port/action.rs:28-41`](../../../userland/capsule_driver_xhci/src/controller/port/action.rs#L28-L41 "port_action"), `PortAction::Reset`).

## Transfers

| Kind | Used for | Limits |
|---|---|---|
| Control, on endpoint 0 | descriptors and class requests | 5 s each, `TRANSFER_TIMEOUT_MS` in [`userland/capsule_driver_xhci/src/controller/transfer/wait_transfer_completion.rs:27-29`](../../../userland/capsule_driver_xhci/src/controller/transfer/wait_transfer_completion.rs#L27-L29 "TRANSFER_TIMEOUT_MS") |
| Interrupt IN | keyboard and mouse reports, HCI events | 4 endpoints per device beside one bulk pair, one packet of at most 64 bytes per read, `MAX_INTERRUPT_ENDPOINTS` in `userland/capsule_driver_xhci/src/slots/resources.rs`, `INTERRUPT_IN_MAX` in `userland/capsule_driver_xhci/src/protocol/limits.rs` and `interrupt_limit` in `userland/capsule_driver_xhci/src/slots/admit.rs` |
| Bulk IN and OUT | mass storage | 4096 bytes per transfer, `BULK_MAX` in [`userland/capsule_driver_xhci/src/protocol/limits.rs:52-53`](../../../userland/capsule_driver_xhci/src/protocol/limits.rs#L52-L53 "BULK_MAX"), and 5 s, `BULK_TIMEOUT_MS` in [`userland/capsule_driver_xhci/src/controller/transfer/bulk/wait.rs:30`](../../../userland/capsule_driver_xhci/src/controller/transfer/bulk/wait.rs#L30 "BULK_TIMEOUT_MS") |

Isochronous transfers serve USB audio and cameras: a batch of at most 31 packets and 4096 bytes, with two batches sharing the ring of an endpoint, one in flight while the next is queued (`OP_ISOCH_OUT`, `OP_ISOCH_IN` in `userland/capsule_driver_xhci/src/protocol/ops.rs`; `ISOCH_PACKETS_MAX`, `ISOCH_MAX` in `userland/capsule_driver_xhci/src/protocol/limits.rs`). Interrupt OUT carries one report per request (`OP_INTERRUPT_OUT`).

A command such as Address Device gets 5 s ([`userland/capsule_driver_xhci/src/controller/command/wait_command_completion.rs:26-28`](../../../userland/capsule_driver_xhci/src/controller/command/wait_command_completion.rs#L26-L28 "COMPLETION_TIMEOUT_MS"), `COMPLETION_TIMEOUT_MS`), and one that does not complete is aborted so the commands behind it are not stuck ([`userland/capsule_driver_xhci/src/controller/command/wait_command_completion.rs:26`](../../../userland/capsule_driver_xhci/src/controller/command/wait_command_completion.rs#L26 "COMPLETION_TIMEOUT_MS"), `abort`). After a STALL, another error or a timeout, the endpoint is reset or stopped and its ring moved past the failed transfer ([`userland/capsule_driver_xhci/src/controller/command/wait_command_completion.rs:26-52`](../../../userland/capsule_driver_xhci/src/controller/command/wait_command_completion.rs#L26-L52 "COMPLETION_TIMEOUT_MS"), `recover_endpoint`).

## Operations and access

`driver.xhci0` serves service [endpoint](../../overview/glossary-dma-pool.md#endpoint) 4206 ([`userland/capsule_driver_xhci/Capsule.mk:14`](../../../userland/capsule_driver_xhci/Capsule.mk#L14 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`). Its operations are health check, controller status, port status, enable and disable slot, address device, device and configuration descriptors, transfer ring allocation, control transfer, interrupt IN, and bulk configure, OUT, IN and reset ([`userland/capsule_driver_xhci/src/protocol/ops.rs:21-35`](../../../userland/capsule_driver_xhci/src/protocol/ops.rs#L21-L35 "OP_ADDRESS_DEVICE"), `OP_ADDRESS_DEVICE`). Any other operation is answered `E_INVAL` ([`userland/capsule_driver_xhci/src/protocol/ops.rs:21-41`](../../../userland/capsule_driver_xhci/src/protocol/ops.rs#L21-L41 "OP_ADDRESS_DEVICE"), `E_INVAL`). Port status reports each root port as free, addressed or claimed by a class driver, so one class driver does not reset a device another is still reading ([`userland/capsule_driver_xhci/src/slots/table/port_state.rs:17-27`](../../../userland/capsule_driver_xhci/src/slots/table/port_state.rs#L17-L27 "OP_ADDRESS_DEVICE"), `PORT_CLAIMED`).

The capsule holds the capabilities IPC, Memory, Driver, DeviceEnum, Mmio, Irq and Dma, the [capability word](../../overview/glossary-boot-root-record.md#capability-word) 0xF8018 ([`userland/capsule_driver_xhci/Capsule.mk:17-18`](../../../userland/capsule_driver_xhci/Capsule.mk#L17-L18 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`).

## Controllers without a driver

EHCI, OHCI and UHCI controllers are listed by the inventory of the kernel and get no driver ([`src/hardware/inventory/missing.rs:31-33`](../../../src/hardware/inventory/missing.rs#L31-L33 "_"), `UsbEhci`; [`src/hardware/inventory/classify_serial_bus.rs:26-33`](../../../src/hardware/inventory/classify_serial_bus.rs#L26-L33 "UsbEhci"), `classify_serial_bus`). On a machine whose ports hang off such a controller, USB devices do not work in NONOS.

The USB network adapter capsules (CDC-ECM, CDC-NCM, RNDIS, ASIX AX88179, Realtek RTL8153) exist as source under `userland/`, but the build includes none of them ([`mk/20-build.mk:792-811`](../../../mk/20-build.mk#L792-L811 "capsule_driver_xhci"), `capsule_driver_xhci`), and the kernel would not let them send to `driver.xhci0` (`src/services/registry/held_table.rs:32`, `driver.xhci0`).

## How it was verified

- `userland/xhci_proofs` is the [proof crate](../../overview/glossary-peer-list.md#proof-crate) for the controller. It runs the TRB layer, the event ring and the bring-up against a register window and host DMA memory. Its flake check fails on this commit: clippy, run with warnings as errors, rejects two assertions in its tests ([`userland/xhci_proofs/libc_shim/src/clock.rs:35`](../../../userland/xhci_proofs/libc_shim/src/clock.rs#L35 "slept_ms"), `slept_ms`; [`userland/xhci_proofs/src/event_ring/address_tests.rs:40`](../../../userland/xhci_proofs/src/event_ring/address_tests.rs#L40 "SET_ADDRESS_SETTLE_MS"), `SET_ADDRESS_SETTLE_MS`). The check recorded no test count.
- `userland/usb_proofs` covers the class side, with keyboards, mice and tablets checked against the controller request limits: 74 tests pass on this commit. `userland/usb_hub_proofs` covers the hub class, its walk and the virtual ports: 24 tests.
- Ten of the twelve QEMU command lines in `mk/40-run.mk` attach a `qemu-xhci` controller ([`mk/10-qemu.mk:107-110`](../../../mk/10-qemu.mk#L107-L110 "QEMU_USB"), `QEMU_USB`), and so does every `make boot` ([`tools/nonos_qemu/machine.py:193-195`](../../../tools/nonos_qemu/machine.py#L193-L195 "devices"), `devices`). Those boots take the keyboard and mouse from PS/2. The comment on `QEMU_USB` gives the reason: USB HID interrupt-IN transfers were not serviced under the macOS hvf accelerator. That host behaviour is not tested in this release.
- USB has not been tested on hardware in this release.

## See also

- [USB keyboards and mice](hid.md)
- [USB hubs](hubs.md)
- [USB mass storage](../storage/usb-mass-storage.md)
- [The driver model](../README.md)
- [Broker API](../broker-api.md)
- [Input drivers](../input/README.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
