# capsule_driver_ohci

Status: wired and signed. The kernel mirror (`src/hardware/ohci_capsule`) embeds and spawns it under `nonos-capsule-driver-ohci` (the `microkernel-driver-ohci` build, [`Cargo.toml:971`](../../Cargo.toml#L971 "microkernel-driver-ohci")) when the inventory sees `UsbOhci`, a function of class 0Ch, subclass 03h, interface 10h ([`src/hardware/inventory/classify_serial_bus.rs:27`](../../src/hardware/inventory/classify_serial_bus.rs#L27 "UsbOhci")). `driver.ohci0` is held to the USB class drivers ([`src/services/registry/held_table.rs:55`](../../src/services/registry/held_table.rs#L55 "USB_CLIENTS")). Its trust set is in `nonos-data/trust/capsules`, and the Standard image carries it: `microkernel-full-gui` names the feature ([`Cargo.toml:1294`](../../Cargo.toml#L1294 "nonos-capsule-driver-ohci")).

## Role

`capsule_driver_ohci` drives an OpenHCI host controller, the USB 1.1 host of AMD, SiS, NEC and Apple chipsets and of VirtualBox (106b:003f) and QEMU `pci-ohci`, and serves on `driver.ohci0` the host wire `driver.xhci0` serves ([`src/wire/mod.rs:17-19`](src/wire/mod.rs#L17-L19 "every class driver speaks")). The class drivers find it through `src/services/registry/usb_hosts.rs`, third after xHCI and EHCI ([`src/services/registry/usb_hosts.rs:29-30`](../../src/services/registry/usb_hosts.rs#L29-L30 "USB_HOSTS")), and use it unchanged.

```text
class driver --NXHC--> driver.ohci0 --MMIO grant, DMA region--> OHCI --> devices
```

Every OHCI function on the machine, up to 8, is served as one host: root ports are numbered on, controller after controller, and a slot is bound to the controller it is addressed on. This front is shared with `driver.uhci0` and `driver.ehci0` and mounted by path ([`src/server/mod.rs:26-27`](src/server/mod.rs#L26-L27 "many"), [`userland/capsule_driver_uhci/src/server/many/front.rs:23`](../capsule_driver_uhci/src/server/many/front.rs#L23 "MAX_HC")).

## What it takes and refuses

A broker record is taken when it is class 0x0C, subclass 0x03, interface 0x10, with memory BAR0 of at least 0x90 bytes, the registers through the 15th root port ([`src/facts/pci.rs:20-26`](src/facts/pci.rs#L20-L26 "MMIO_MIN"), [`src/setup/discover.rs:55-63`](src/setup/discover.rs#L55-L63 "is_ohci")). At most 128 broker records are read ([`src/setup/discover.rs:27`](src/setup/discover.rs#L27 "MAX_DEVICES")). With no OHCI the driver says so and exits before claiming anything ([`src/main.rs:41-55`](src/main.rs#L41-L55 "start_driver")).

| Item | Value |
|---|---|
| Spawn | after EHCI, as its companion, only when `UsbOhci` is present ([`src/userspace/init/spawn_plan/drivers_usb_companions.rs:27-36`](../../src/userspace/init/spawn_plan/drivers_usb_companions.rs#L27-L36 "spawn_ohci")) |
| Service | `driver.ohci0` on port 4510, reply port 4511 ([`src/hardware/ohci_capsule/spawn.rs:35-38`](../../src/hardware/ohci_capsule/spawn.rs#L35-L38 "SERVICE_PORT")) |
| Capabilities | IPC, Memory, DeviceEnum, Driver, Mmio, Dma; no port I/O or IRQ ([`src/hardware/ohci_capsule/spawn.rs:54-62`](../../src/hardware/ohci_capsule/spawn.rs#L54-L62 "requested_caps")); `CAPSULE_REQUIRED_CAPS` 0xB8018 ([`Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")) |

## What it owns

- The claim on each function, given back when dropped, which takes every grant with it ([`src/setup/claim.rs:22-41`](src/setup/claim.rs#L22-L41 "mk_device_release")).
- BAR0, granted at exactly its size; QEMU `pci-ohci` BAR0 is 256 bytes ([`src/facts/pci.rs:28-34`](src/facts/pci.rs#L28-L34 "register_grant")).
- One coherent DMA region below 4 GiB of 68 KiB: the HCCA, the control ED, 8 interrupt EDs, 32 bulk EDs (two per slot), their TDs, a 512-byte control buffer, 64-byte interrupt buffers, a 4 KiB bulk buffer and 15 polled buffers of 4 KiB ([`src/sched/layout.rs:24-52`](src/sched/layout.rs#L24-L52 "REGION"), [`src/setup/sequence.rs:50-55`](src/setup/sequence.rs#L50-L55 "MK_DMA_MAP_DMA32")). Every access is bounded to the region; one past it is refused and the request answered `E_IO` ([`src/platform/span.rs:16-19`](src/platform/span.rs#L16-L19 "refused"), [`src/server/dispatch.rs:57-71`](src/server/dispatch.rs#L57-L71 "dispatch")).
- Slots 1 to 16, slot `s` being USB address `s` ([`src/devices/table.rs:24-25`](src/devices/table.rs#L24-L25 "DEVS")).

## Bring-up steps

`start_driver` retries a failing bring-up for 10 000 ms, sleeping 100 ms doubling to 3200 ms between attempts ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS"), [`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")). One attempt ([`src/setup/sequence.rs:42-63`](src/setup/sequence.rs#L42-L63 "run")):

1. Claim the function; enable memory decode and bus mastering, and disable INTx, since the driver polls ([`src/setup/pci.rs:26-31`](src/setup/pci.rs#L26-L31 "MK_PCI_CMD_INTX_DISABLE")).
2. Map BAR0 and the schedule region.
3. Take the controller from firmware: an SMM owner is sent an ownership change request and given 500 ms; legacy keyboard emulation is turned off where present ([`src/hc/own.rs:31-41`](src/hc/own.rs#L31-L41 "SMM_KEPT"), [`src/facts/bounds.rs:22`](src/facts/bounds.rs#L22 "OWNERSHIP_MS")).
4. Disable every interrupt, keep the frame interval firmware tuned if within 30 bit times of 11999, build the lists, host reset within 10 ms, then give the HCCA and list heads, frame interval, periodic start at 90%, the low-speed threshold, and make it operational with periodic, control and bulk lists on at a 4:1 control to bulk ratio ([`src/hc/start.rs:35-64`](src/hc/start.rs#L35-L64 "HCFS_OPERATIONAL"), [`src/hc/interval.rs:26-35`](src/hc/interval.rs#L26-L35 "FI_SLACK")).
5. Power the root ports unless they are always powered, and wait power-good, 20 ms at least ([`src/hc/power.rs:26-37`](src/hc/power.rs#L26-L37 "POWER_MIN_MS")).

The first controller started, every other one found is brought up once and added; one that fails is left out ([`src/setup/host.rs:35-46`](src/setup/host.rs#L35-L46 "find_all")).

## Host wire

A 20-byte header (magic 0x4E58_4843, version 1, op, flags, request id, payload length), then the body; a reply echoes op, flags and id and starts with an i32 status ([`src/wire/header.rs:17-24`](src/wire/header.rs#L17-L24 "MAGIC")). A request holds at most 4 + 4096 body bytes, a reply as much after its status ([`src/wire/limits.rs:27-31`](src/wire/limits.rs#L27-L31 "REQUEST_MAX")). A frame that does not decode is still answered, `E_INVAL` with its op and id ([`src/run.rs:50-58`](src/run.rs#L50-L58 "unknown")).

| Op | Code | Notes |
|---|---|---|
| HEALTHCHECK, PORT_STATUS | 0x0001, 0x0003 | every controller in turn, then the virtual ports of children parked below hubs ([`userland/capsule_driver_uhci/src/server/many/ports.rs:30-62`](../capsule_driver_uhci/src/server/many/ports.rs#L30-L62 "ports")) |
| ENABLE_SLOT, DISABLE_SLOT | 0x0004, 0x0005 | lowest free slot; a slot given back has its EDs retired and its port disabled |
| ADDRESS_DEVICE | 0x0006 | port reset (50 ms bound, 10 ms recovery), EP0 size read at address 0, `SET_ADDRESS`, 10 ms ([`src/hc/port.rs:34-49`](src/hc/port.rs#L34-L49 "RESET_STUCK"), [`src/facts/bounds.rs:27-33`](src/facts/bounds.rs#L27-L33 "SET_ADDRESS_MS")); a virtual port is a claim on the parked child |
| GET_DEVICE/CONFIG_DESCRIPTOR, CONTROL_TRANSFER | 0x0007, 0x0008, 0x000B | data stage at most 512 bytes ([`src/server/handlers/control.rs:42`](src/server/handlers/control.rs#L42 "CTRL_MAX")) |
| ALLOC_TRANSFER_RING, INTERRUPT_IN | 0x0009, 0x000E | 8 interrupt EDs, 2 per slot, else `E_BUSY`; `E_AGAIN` while no report ([`userland/capsule_driver_uhci/src/server/many/intr_place.rs:27`](../capsule_driver_uhci/src/server/many/intr_place.rs#L27 "PER_SLOT")) |
| CONFIGURE_BULK, BULK_OUT, BULK_IN, RESET_BULK | 0x0010 to 0x0013 | 1 to 4096 bytes; a STALL is `E_PIPE` and the pipe is reset to DATA0 ([`src/server/handlers/transfer.rs:41-58`](src/server/handlers/transfer.rs#L41-L58 "BULK_MAX")) |
| BULK_IN_POLL | 0x0014 | a TD left armed in a place of its own; with all 15 places held a first poll is `E_BUSY` ([`src/server/handlers/poll.rs:17-23`](src/server/handlers/poll.rs#L17-L23 "E_BUSY")) |
| ADDRESS_ROUTED, CONFIGURE_HUB | 0x0020, 0x0021 | a full- or low-speed device below a hub, with no TT; the root port is left alone ([`src/server/handlers/hub.rs:16-19`](src/server/handlers/hub.rs#L16-L19 "OP_ADDRESS_ROUTED")) |
| OP_PARK | 0x0022 | from `driver.usb_hub0`: child and hub on one controller, both slots held by the sender ([`userland/capsule_driver_uhci/src/server/many/park.rs:28-45`](../capsule_driver_uhci/src/server/many/park.rs#L28-L45 "park")) |

Isochronous ops and any op not listed answer `E_INVAL` ([`src/wire/ops.rs:17-18`](src/wire/ops.rs#L17-L18 "E_INVAL")). Past the status ops and ENABLE_SLOT, the slot a request names must belong to the client that enabled it, else `E_PERM`; a holder the kernel reports gone is replaced by the next client that asks ([`userland/capsule_driver_uhci/src/server/many/serve.rs:45-55`](../capsule_driver_uhci/src/server/many/serve.rs#L45-L55 "admits"), [`userland/capsule_driver_uhci/src/server/many/owners.rs:32-43`](../capsule_driver_uhci/src/server/many/owners.rs#L32-L43 "admits")). Statuses: -1, -5, -11, -16, -22, -32 ([`src/wire/limits.rs:21-26`](src/wire/limits.rs#L21-L26 "E_PIPE")).

## Waits, failure and recovery

Control and bulk transfers are waited on for 5000 ms; an ED being rewritten is skipped for 5 ms first ([`src/facts/bounds.rs:34-38`](src/facts/bounds.rs#L34-L38 "FRAME_MS")). A TD retired with any condition code but NoError is taken as a halt, never as success ([`src/sched/clean.rs:17-20`](src/sched/clean.rs#L17-L20 "never as success")). Every 1000 ms the loop gives back the slots of clients that exited, except a child parked below a hub ([`src/run.rs:29-43`](src/run.rs#L29-L43 "SWEEP_MS"), [`userland/capsule_driver_uhci/src/server/many/owners.rs:48-57`](../capsule_driver_uhci/src/server/many/owners.rs#L48-L57 "sweep")). No interrupt is bound: the controller is polled ([`src/hc/start.rs:42`](src/hc/start.rs#L42 "HC_INTERRUPT_DISABLE")).

| Exit code | Meaning |
|---|---|
| 2 | no OHCI function; nothing claimed ([`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT")) |
| 6 | every attempt failed within the budget; all claims released ([`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP")) |

## How it is tested

[`ohci_proofs`](../ohci_proofs/README.md) mounts the shipping facts, schedule, transfers, slot table, wire and handlers against a model controller: registers, SMM owner flag, a root hub of three ports, and a frame runner that walks the periodic, control and bulk lists packet by packet with the toggle carried in the ED, over the devices of `uhci_proofs`. It covers start and its failure bounds, ports and slots, control transfers and faults, interrupt reports, bulk and polled IN, places, two controllers as one host, recovery, and hubs through the walk of `nonos_usb_hub`. The QEMU and hardware evidence is on the release page.

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [The implemented surface, the wire format, state ownership, operating rules, privacy, the runtime lifecycle and the failure model](docs/runtime.md)
- [The release target, evidence and checklist](docs/release.md)

## Explicit non-goals today

No isochronous TDs, no interrupts, no suspend, no EHCI companion hand-off (that is the work of EHCI).
