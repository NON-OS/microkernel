# capsule_driver_vmmdev

## Role

`capsule_driver_vmmdev` drives the guest device of VirtualBox (PCI 80ee:cafe) for one thing: mouse integration. With it on, the pointer of the guest follows the host without a capture, the way the virtio tablet does in QEMU.
It introduces the guest, asks the host for the mouse events alone, offers the host no capability, and posts each new host pointer position onto the kernel input ring in the shared absolute range ([`userland/capsule_driver_vmmdev/src/setup/sequence.rs:17-22`](src/setup/sequence.rs#L17-L22 "mouse integration")).
Buttons and the wheel still come from the PS/2 mouse, which the host keeps feeding; a click lands at the position posted here ([`userland/capsule_driver_vmmdev/src/post.rs:17-19`](src/post.rs#L17-L19 "PS/2 mouse")).

```text
host pointer --VMMDev event--> driver.vmmdev0 --INPUT_KIND_POINTER_ABS--> kernel ring --> input_router
host buttons, wheel --PS/2 mouse--> driver.ps2_kbd0 --> kernel ring --> input_router
```

## Device, spawn and authority

Discovery reads at most 128 records and takes the first PCI function 80ee:cafe with BAR 0 in I/O space (the request port) and BAR 1 in memory (VMMDevMemory, the event page) ([`userland/capsule_driver_vmmdev/src/discover.rs:24`](src/discover.rs#L24 "MAX_DEVICES"), [`userland/capsule_driver_vmmdev/src/discover.rs:45-52`](src/discover.rs#L45-L52 "is_match"), [`userland/capsule_driver_vmmdev/src/constants/pci.rs:17-26`](src/constants/pci.rs#L17-L26 "MEMORY_BAR")).
The kernel spawns it only where the inventory holds an `InputVmmdev` function, 80ee:cafe of PCI class 08h ([`src/userspace/init/spawn_plan/vm/input.rs:44-57`](../../src/userspace/init/spawn_plan/vm/input.rs#L44-L57 "InputVmmdev"), [`src/hardware/inventory/classify.rs:42`](../../src/hardware/inventory/classify.rs#L42 "InputVmmdev")), as `driver.vmmdev0` on service port 4284, reply port 4285 ([`src/hardware/vmmdev_capsule/spawn.rs:35-38`](../../src/hardware/vmmdev_capsule/spawn.rs#L35-L38 "SERVICE_PORT")).
The endpoint is held to the kernel alone and nothing calls the driver: it serves no IPC ops ([`src/services/registry/held_table.rs:36`](../../src/services/registry/held_table.rs#L36 "driver.vmmdev0")). The broker scopes its claims to 80ee:cafe ([`src/hardware/broker/scope_table.rs:73`](../../src/hardware/broker/scope_table.rs#L73 "driver.vmmdev0")).

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`, `Pio`, `InputSource`; no `Irq`, the driver polls ([`src/hardware/vmmdev_capsule/spawn.rs:55-65`](../../src/hardware/vmmdev_capsule/spawn.rs#L55-L65 "requested_caps")). `CAPSULE_REQUIRED_CAPS = 0x3B8018`, `Debug` optional, `CAPSULE_OPTIONAL_CAPS = 0x100` ([`tools/nix/capsules.json:3347-3348`](../../tools/nix/capsules.json#L3347-L3348 "required_caps")).

## What it owns

| Grant | Size | Check | Source |
|---|---|---|---|
| Port grant on BAR 0 | at least 4 ports | smaller is refused | [`userland/capsule_driver_vmmdev/src/setup/claim.rs:56-63`](src/setup/claim.rs#L56-L63 "port_count") |
| MMIO map of BAR 1 | 4096 bytes | size and version words checked at bring-up | [`userland/capsule_driver_vmmdev/src/setup/claim.rs:64-69`](src/setup/claim.rs#L64-L69 "MEMORY_MAP_BYTES") |
| Coherent DMA page for requests | 4096 bytes, below 4 GiB | short or high grants given back | [`userland/capsule_driver_vmmdev/src/setup/page.rs:23-35`](src/setup/page.rs#L23-L35 "MK_DMA_MAP_DMA32") |

The PCI command register gets memory decode, Bus Master and Interrupt Disable ([`userland/capsule_driver_vmmdev/src/setup/claim.rs:30-33`](src/setup/claim.rs#L30-L33 "COMMAND_BITS")).

## Bring-up, in order

1. Claim, command bits, port grant, event page map, request page ([`userland/capsule_driver_vmmdev/src/setup/claim.rs:42-73`](src/setup/claim.rs#L42-L73 "request_page")).
2. The event page must read version 1 and a size of at least 32 bytes and no larger than BAR 1 ([`userland/capsule_driver_vmmdev/src/setup/sequence.rs:38-45`](src/setup/sequence.rs#L38-L45 "MEMORY_SIZE_MIN"), [`userland/capsule_driver_vmmdev/src/constants/req.rs:41-43`](src/constants/req.rs#L41-L43 "MEMORY_VERSION")).
3. `GET_HOST_VERSION`: a host that does not answer is no VMMDev.
4. `REPORT_GUEST_INFO` with interface version 0x00010004 and an unknown 64-bit OS type, no Guest Additions version claimed ([`userland/capsule_driver_vmmdev/src/req/guest.rs:41-43`](src/req/guest.rs#L41-L43 "OS_TYPE_UNKNOWN_X64"), [`userland/capsule_driver_vmmdev/src/constants/req.rs:36-38`](src/constants/req.rs#L36-L38 "INTERFACE_VERSION")).
5. `CTL_GUEST_FILTER_MASK`: only the mouse position event (bit 9) on, all others off ([`userland/capsule_driver_vmmdev/src/req/guest.rs:45-47`](src/req/guest.rs#L45-L47 "EVENT_MOUSE_POSITION")).
6. `SET_GUEST_CAPABILITIES`: none set, all cleared, so the host sends no display, host window integration, balloon or shared-service traffic ([`userland/capsule_driver_vmmdev/src/req/guest.rs:17-20`](src/req/guest.rs#L17-L20 "balloon"), [`userland/capsule_driver_vmmdev/src/req/guest.rs:49-51`](src/req/guest.rs#L49-L51 "set_no_capabilities")).
7. `ACKNOWLEDGE_EVENTS` clears anything pending.
8. Last, `SET_MOUSE_STATUS` with "guest can absolute" and "new protocol". It is last because the host then stops moving the PS/2 pointer, so a bring-up that failed after it would leave the guest without one ([`userland/capsule_driver_vmmdev/src/setup/sequence.rs:47-54`](src/setup/sequence.rs#L47-L54 "GUEST_CAN_ABSOLUTE")).

The boot line names the VirtualBox version of the host ([`userland/capsule_driver_vmmdev/src/say.rs:33-39`](src/say.rs#L33-L39 "mouse integration on")).

## Request wire

Each request is a 24-byte header (size, version 0x00010001, type, status, two reserved words) and a body of at most 16 bytes at the start of the request page ([`userland/capsule_driver_vmmdev/src/constants/req.rs:19-22`](src/constants/req.rs#L19-L22 "BODY_MAX")).
The driver presets the status to -1, writes the 32-bit bus address of the page to the request port, and reads status and body straight back, since the host answers within that write; a negative status fails the request ([`userland/capsule_driver_vmmdev/src/req/page.rs:54-68`](src/req/page.rs#L54-L68 "RC_UNANSWERED")).

| Request | Type | Source |
|---|---|---|
| `GET_MOUSE_STATUS`, `SET_MOUSE_STATUS` | 1, 2 | [`userland/capsule_driver_vmmdev/src/constants/req.rs:27-28`](src/constants/req.rs#L27-L28 "SET_MOUSE_STATUS") |
| `GET_HOST_VERSION` | 4 | [`userland/capsule_driver_vmmdev/src/constants/req.rs:29`](src/constants/req.rs#L29 "GET_HOST_VERSION") |
| `ACKNOWLEDGE_EVENTS`, `CTL_GUEST_FILTER_MASK` | 41, 42 | [`userland/capsule_driver_vmmdev/src/constants/req.rs:30-31`](src/constants/req.rs#L30-L31 "ACKNOWLEDGE_EVENTS") |
| `REPORT_GUEST_INFO`, `SET_GUEST_CAPABILITIES` | 50, 56 | [`userland/capsule_driver_vmmdev/src/constants/req.rs:32-33`](src/constants/req.rs#L32-L33 "REPORT_GUEST_INFO") |

## Poll loop and data path

Every 4 ms while idle the driver reads the pending byte at offset 8 of the event page ([`userland/capsule_driver_vmmdev/src/constants/mouse.rs:31-32`](src/constants/mouse.rs#L31-L32 "POLL_MS"), [`userland/capsule_driver_vmmdev/src/regs/memory.rs:50-54`](src/regs/memory.rs#L50-L54 "have_events")).
When it is raised: acknowledge the events; on a mouse position event read the mouse status; if the host integration is on, scale x and y from 0..0xFFFF into 0..`INPUT_ABS_MAX` and post `INPUT_KIND_POINTER_ABS` once per new position ([`userland/capsule_driver_vmmdev/src/serve.rs:38-55`](src/serve.rs#L38-L55 "input_abs_scale"), [`userland/capsule_driver_vmmdev/src/constants/mouse.rs:25-29`](src/constants/mouse.rs#L25-L29 "RANGE_MAX")).
With integration off the host moves the PS/2 pointer itself and nothing is posted. A post the ring refuses is not remembered, so the next event carries the position anew ([`userland/capsule_driver_vmmdev/src/post.rs:23-36`](src/post.rs#L23-L36 "post_position")).
A request that fails in the loop skips that look; the loop never exits ([`userland/capsule_driver_vmmdev/src/serve.rs:29-35`](src/serve.rs#L29-L35 "step")).

## Failure and exit codes

Every bring-up step names its failure and gives back the request page, the event page, the port grant and the claim, newest first ([`userland/capsule_driver_vmmdev/src/setup/grants.rs:31-42`](src/setup/grants.rs#L31-L42 "mk_device_release")). The shared start retries within 10000 ms ([`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")).
Exit 1 on a failed heap init, 2 (`EXIT_ABSENT`) with no device, 6 (`EXIT_GAVE_UP`) when every attempt failed ([`userland/capsule_driver_vmmdev/src/main.rs:34`](src/main.rs#L34 "EXIT_HEAP_INIT"), [`userland/libc/src/bringup/policy.rs:31-34`](../libc/src/bringup/policy.rs#L31-L34 "EXIT_GAVE_UP")).

## Privacy

No HGCM connection is made, so the host can neither push nor pull clipboard, files or properties; nothing is stored. The driver keeps only the last position posted ([`userland/capsule_driver_vmmdev/src/setup/driver.rs:26-27`](src/setup/driver.rs#L26-L27 "last")).

## Images and testing

Built in by `nonos-capsule-driver-vmmdev`, carried by `microkernel-driver-vmmdev` and `microkernel-full-gui` ([`Cargo.toml:1001-1005`](../../Cargo.toml#L1001-L1005 "microkernel-driver-vmmdev"), [`Cargo.toml:1274-1313`](../../Cargo.toml#L1274-L1313 "microkernel-full-gui")).
`userland/vmmdev_proofs` includes the shipping source by path and answers the request port with a model of VMMDev ([`userland/vmmdev_proofs/src/lib.rs:17-37`](../vmmdev_proofs/src/lib.rs#L17-L37 "model of VMMDev")).

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire format, state and release](docs/lifecycle.md)

## Explicit non-goals today

No display change hints (the compositor takes its size once), no guest windows on the host desktop, no HGCM services, no ballooning, no host time, no heartbeat.

## Verification

- Build: `make -B nonos-mk-driver-vmmdev`
- Proofs: `cd userland/vmmdev_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
