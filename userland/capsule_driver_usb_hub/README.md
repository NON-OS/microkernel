# capsule_driver_usb_hub

Status: wired and signed. The kernel mirror (`src/hardware/usb_hub_capsule`) embeds it under `nonos-capsule-driver-usb-hub` ([`src/hardware/usb_hub_capsule/embed.rs:21`](../../src/hardware/usb_hub_capsule/embed.rs#L21 "nonos-capsule-driver-usb-hub")) and spawns it wherever the inventory sees a USB host, after the host drivers. Its trust set is in `nonos-data/trust/capsules`, and the Standard image carries it: `microkernel-full-gui` names the feature ([`Cargo.toml:1296`](../../Cargo.toml#L1296 "nonos-capsule-driver-usb-hub")). The coverage table records it as never booted behind a real hub ([`docs/hardware/coverage-parts.tsv:40`](../../docs/hardware/coverage-parts.tsv#L40 "never booted behind a real hub")).

## Role

`driver.usb_hub0` is the one walker of every USB hub. On every USB host (`driver.xhci0`, `driver.ehci0`, `driver.ohci0`, `driver.uhci0`, searched in that order, [`src/services/registry/usb_hosts.rs:29-30`](../../src/services/registry/usb_hosts.rs#L29-L30 "USB_HOSTS")) it looks at the root ports for hubs, brings each hub up, and walks its ports. A hub below a hub is brought up the same way. Every other device below a hub is addressed through the host and parked with it (`OP_PARK`). The host then lists it beside its root ports as a virtual port, and a class driver claims it as it claims a root port.

```text
hub port --reset by usb_hub0--> OP_ADDRESS_ROUTED --> OP_PARK --> host
class driver --ENABLE_SLOT, ADDRESS_DEVICE(virtual port)--> host
```

The hub class, the walk, the root-port pass and the parking are the library `nonos_usb_hub` ([`Cargo.toml:25`](Cargo.toml#L25 "nonos_usb_hub")). This capsule holds the host wire client (`src/wire.rs`, `src/control.rs`, `src/host.rs`, `src/link.rs`), the root port list (`src/ports.rs`) and the loop (`src/run.rs`, `src/serve.rs`). The host list helper is mounted by path from `nonos_usbnet` ([`src/main.rs:31-32`](src/main.rs#L31-L32 "hosts")).

## What it takes and refuses

| Device | Outcome |
|---|---|
| A hub on a root port | its configuration selected, status endpoint set, kept for the walk ([`userland/nonos_usb_hub/src/parker.rs:42-51`](../nonos_usb_hub/src/parker.rs#L42-L51 "as_hub")) |
| Anything else on a root port | its slot is given back at once and the port is left alone until it empties or changes ([`userland/nonos_usb_hub/src/roots.rs:58-64`](../nonos_usb_hub/src/roots.rs#L58-L64 "as_hub")) |
| A root port with a nonzero owner byte | not touched ([`userland/nonos_usb_hub/src/roots.rs:54`](../nonos_usb_hub/src/roots.rs#L54 "owner")) |
| A hub below a hub | brought up the same way, at most 5 tiers ([`userland/nonos_usb_hub/src/route.rs:26`](../nonos_usb_hub/src/route.rs#L26 "MAX_HUB_DEPTH")) |
| Any other device below a hub | its 8-byte device descriptor head read, its EP0 size checked against the speed, then parked ([`userland/nonos_usb_hub/src/parker.rs:59-62`](../nonos_usb_hub/src/parker.rs#L59-L62 "ep0_size")) |
| A device whose EP0 size the speed does not allow | not parked ([`userland/nonos_usb_hub/src/parker.rs:61`](../nonos_usb_hub/src/parker.rs#L61 "ep0_size")) |

A hub descriptor names at most 15 ports ([`userland/nonos_usb_hub/src/descriptor.rs:29`](../nonos_usb_hub/src/descriptor.rs#L29 "MAX_HUB_PORTS")). Nothing is bound here: the class is left to the class drivers ([`userland/nonos_usb_hub/src/parker.rs:16-18`](../nonos_usb_hub/src/parker.rs#L16-L18 "Nothing is bound here")).

## How it is found and spawned

The spawn plan starts the hub walker first among the class drivers ([`src/userspace/init/spawn_plan/drivers_usb.rs:27`](../../src/userspace/init/spawn_plan/drivers_usb.rs#L27 "drivers_usb_hub")), and only when a host family with a driver is present: xHCI, EHCI, OHCI or UHCI ([`src/userspace/init/spawn_plan/usb_host.rs:41-50`](../../src/userspace/init/spawn_plan/usb_host.rs#L41-L50 "DRIVEN")). With no host it logs "no USB host present" and is not spawned ([`src/userspace/init/spawn_plan/drivers_usb_hub.rs:24-27`](../../src/userspace/init/spawn_plan/drivers_usb_hub.rs#L24-L27 "no USB host present")).

| Item | Value |
|---|---|
| Service | `driver.usb_hub0` on port 4516 ([`src/hardware/usb_hub_capsule/spawn.rs:35-36`](../../src/hardware/usb_hub_capsule/spawn.rs#L35-L36 "SERVICE_PORT")) |
| Reply port | 4517 ([`src/hardware/usb_hub_capsule/spawn.rs:38`](../../src/hardware/usb_hub_capsule/spawn.rs#L38 "REPLY_PORT")) |
| Who may send | no capsule: the endpoint is held `KERNEL_ONLY` ([`src/services/registry/held_table.rs:40`](../../src/services/registry/held_table.rs#L40 "KERNEL_ONLY")) |
| Hosts | first on the client list of every USB host, xHCI included ([`src/services/registry/held_lists.rs:32-33`](../../src/services/registry/held_lists.rs#L32-L33 "driver.usb_hub0"), [`src/services/registry/held_lists.rs:55-56`](../../src/services/registry/held_lists.rs#L55-L56 "driver.usb_hub0")) |
| Capabilities | IPC and Memory, Debug only in a serial-debug build ([`src/hardware/usb_hub_capsule/spawn.rs:56-58`](../../src/hardware/usb_hub_capsule/spawn.rs#L56-L58 "requested_caps")); `CAPSULE_REQUIRED_CAPS` 0x18 ([`Capsule.mk:17`](Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS")) |
| Hardware | none of its own: no MMIO, IRQ, DMA or PIO; every request goes through a host wire ([`Capsule.mk:15-16`](Capsule.mk#L15-L16 "Mmio")) |

## IPC it serves

The service inbox answers `HEALTHCHECK` (op 0x0001) with status 0 and any other op with -22 ([`src/serve.rs:24-37`](src/serve.rs#L24-L37 "OP_HEALTHCHECK")). A request shorter than the 20-byte header, or from sender 0, gets no reply ([`src/serve.rs:33`](src/serve.rs#L33 "HDR_LEN")). Class drivers talk to the hosts, never to the walker ([`src/serve.rs:16-17`](src/serve.rs#L16-L17 "class drivers talk to the hosts")).

## Host wire it calls

Each call is a 20-byte header (magic 0x4E58_4843, version 1, op, request id, payload length) and a body; the reply payload starts with a 4-byte status ([`src/wire.rs:24-26`](src/wire.rs#L24-L26 "MAGIC")).

| Op | Code | Use |
|---|---|---|
| `OP_PORT_STATUS` | 0x0003 | the root port list; entries of kind 0 only, virtual ports skipped ([`src/ports.rs:36`](src/ports.rs#L36 "filter")) |
| `OP_ENABLE_SLOT`, `OP_DISABLE_SLOT` | 0x0004, 0x0005 | a slot for each device tried, given back on failure or unplug |
| `OP_ADDRESS_DEVICE` | 0x0006 | a root port device; reply byte 2 is its speed ([`src/host.rs:67-70`](src/host.rs#L67-L70 "address_root")) |
| `OP_ALLOC_TRANSFER_RING` | 0x0009 | the hub status endpoint ([`src/host.rs:34-38`](src/host.rs#L34-L38 "status_endpoint")) |
| `OP_CONTROL_TRANSFER` | 0x000B | EP0 requests, at most 512 data bytes ([`src/control.rs:28`](src/control.rs#L28 "body")) |
| `OP_ADDRESS_ROUTED`, `OP_CONFIGURE_HUB` | 0x0020, 0x0021 | a device below a hub with its route and TT; a hub with its port count and think time ([`src/wire.rs:36-37`](src/wire.rs#L36-L37 "OP_ADDRESS_ROUTED")) |
| `OP_PARK` | 0x0022 | the parked child: a 12-byte body of slot, parent, port, speed, route, TT and EP0 size ([`userland/nonos_usb_hub/src/park.rs:21-30`](../nonos_usb_hub/src/park.rs#L21-L30 "park_body")) |

Bounds: a request body over 522 bytes is refused before it is sent; a reply is read only as far as it came and as far as its header names, and one with no status or a wrong magic is `E_IO` (-5) ([`src/wire.rs:49-69`](src/wire.rs#L49-L69 "E_IO")). The root port list buffer holds a 4-byte head and 255 entries of 8 bytes ([`src/ports.rs:26`](src/ports.rs#L26 "LIST_MAX")).

## Bring-up and the loop

1. `heap_init`; on failure exit 1 ([`src/main.rs:47-49`](src/main.rs#L47-L49 "heap_init")).
2. Look the hosts up for up to 8 passes of 250 ms, about 2 s, answering the inbox between passes ([`src/run.rs:34-42`](src/run.rs#L34-L42 "LOOKUP_PASSES")). With no host, log absent and exit 2, `EXIT_ABSENT` ([`src/run.rs:43-45`](src/run.rs#L43-L45 "EXIT_ABSENT"), [`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT")).
3. Every pass: look up hosts not yet registered, read each root port list, then walk every hub held ([`src/run.rs:47-56`](src/run.rs#L47-L56 "scan_hubs")).
4. While a hub port is mid bring-up, look at those ports every 10 ms for the rest of the 250 ms pass ([`src/run.rs:36-38`](src/run.rs#L36-L38 "HUB_LOOK_MS"), [`src/run.rs:59-68`](src/run.rs#L59-L68 "busy")).

Each wait in a port bring-up is a deadline, never a sleep: 100 ms debounce, reset first read after 10 ms, 10 ms recovery, and a reset still running after 800 ms has failed ([`userland/nonos_usb_hub/src/timing.rs:22-30`](../nonos_usb_hub/src/timing.rs#L22-L30 "RESET_TIMEOUT_MS")).

## Unplug, failure and retry

- A root port that empties or reports a connect change forgets every hub on it and every device below ([`userland/nonos_usb_hub/src/roots.rs:47-52`](../nonos_usb_hub/src/roots.rs#L47-L52 "forget_root")).
- A device that leaves a hub port has its slot given back; a hub that leaves takes every device below it along ([`userland/nonos_usb_hub/src/forget_slot.rs:26-39`](../nonos_usb_hub/src/forget_slot.rs#L26-L39 "forget_slot"), [`userland/nonos_usb_hub/src/scan_hub.rs:68-71`](../nonos_usb_hub/src/scan_hub.rs#L68-L71 "device unplugged")).
- A root port whose address fails is tried 3 times, then left until it changes ([`userland/nonos_usb_hub/src/node.rs:25`](../nonos_usb_hub/src/node.rs#L25 "TRIES"), [`userland/nonos_usb_hub/src/roots.rs:66-70`](../nonos_usb_hub/src/roots.rs#L66-L70 "E_BUSY")); a busy host (`E_BUSY`) costs no try.
- A port, of a hub or of the root hub, is tried at most 3 times in any minute, counted across disconnects ([`userland/nonos_usb_hub/src/budget.rs:22`](../nonos_usb_hub/src/budget.rs#L22 "TRIES_PER_MINUTE")).
- A hub port that cannot be read ends the try under way ([`userland/nonos_usb_hub/src/scan_hub.rs:57-63`](../nonos_usb_hub/src/scan_hub.rs#L57-L63 "end_try")).

| Exit code | Meaning |
|---|---|
| 1 | the heap could not be set up |
| 2 | no USB host registered within about 2 s |

The capsule does not exit otherwise: the loop never returns ([`src/run.rs:40`](src/run.rs#L40 "run")).

## How it is tested

[`usb_hub_proofs`](../usb_hub_proofs/README.md) runs the `nonos_usb_hub` library and the `nonos_usb_virt` virtual port table against modelled hubs, devices and a clock that moves only when the walk waits, and mounts the `src/wire.rs` of this capsule by path. It models the port bring-up deadlines and try budget, hub descriptors and port status words, route and TT rules, the walk through attach, unplug and refusal, the parking and claim of children, and a wire reply read only as far as it came.

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
