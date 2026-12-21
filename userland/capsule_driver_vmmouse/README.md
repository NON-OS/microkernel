# capsule_driver_vmmouse

## Role

`capsule_driver_vmmouse` drives the VMware absolute pointer (vmmouse): those of VMware, and QEMU on its default PC machines through the vmport device.
With it on, the pointer of the guest follows the host without a capture. It reaches the pointer through backdoor calls made by the kernel on its behalf, and posts the host pointer position, buttons and wheel onto the kernel input ring in the shared absolute range ([`userland/capsule_driver_vmmouse/src/backdoor.rs:22-28`](src/backdoor.rs#L22-L28 "hv_backdoor_into")).

```text
host pointer --backdoor--> driver.vmmouse0 --POINTER_ABS, BUTTON_*, WHEEL--> kernel ring --> input_router
```

## Spawn and authority

There is no PCI function to find and nothing is claimed. The kernel asks GETVERSION once at boot and spawns the driver only where the backdoor answers ([`src/userspace/init/spawn_plan/vm/input.rs:62-80`](../../src/userspace/init/spawn_plan/vm/input.rs#L62-L80 "hv_backdoor_present")), as `driver.vmmouse0` on service port 4300, reply port 4301 ([`src/hardware/vmmouse_capsule/spawn.rs:35-38`](../../src/hardware/vmmouse_capsule/spawn.rs#L35-L38 "SERVICE_PORT")).
The endpoint is held to the kernel alone and nothing calls the driver: it serves no IPC ops ([`src/services/registry/held_table.rs:37`](../../src/services/registry/held_table.rs#L37 "driver.vmmouse0")).

## Backdoor commands

| Command | Value | Use | Source |
|---|---|---|---|
| GETVERSION | 10 | presence: EBX must be the magic 0x564D5868 and EAX not all ones | [`userland/capsule_driver_vmmouse/src/setup.rs:29-32`](src/setup.rs#L29-L32 "MAGIC") |
| ABSPOINTER_DATA | 39 | read queued words | [`userland/capsule_driver_vmmouse/src/constants.rs:20`](src/constants.rs#L20 "CMD_ABSPOINTER_DATA") |
| ABSPOINTER_STATUS | 40 | error in the high 16 bits, queued words in the low 16 | [`userland/capsule_driver_vmmouse/src/constants.rs:34-36`](src/constants.rs#L34-L36 "QUEUE_MASK") |
| ABSPOINTER_COMMAND | 41 | ENABLE 0x45414552, DISABLE 0xF5, REQUEST_ABSOLUTE 0x53424152 | [`userland/capsule_driver_vmmouse/src/constants.rs:27-29`](src/constants.rs#L27-L29 "REQUEST_ABSOLUTE") |

Each call returns EAX, EBX, ECX and EDX, or the refusal of the kernel ([`userland/capsule_driver_vmmouse/src/backdoor.rs:21-27`](src/backdoor.rs#L21-L27 "regs")).

## Bring-up, in order

1. GETVERSION; no answer logs the shared absent line and exits `EXIT_ABSENT` (2) ([`userland/capsule_driver_vmmouse/src/main.rs:47-50`](src/main.rs#L47-L50 "EXIT_ABSENT")).
2. DISABLE first: enabling appends the identity word to whatever is queued, so a pointer left on would answer with an old packet ([`userland/capsule_driver_vmmouse/src/setup.rs:35-39`](src/setup.rs#L35-L39 "disable")).
3. ENABLE, then STATUS must show no error and at least one queued word ([`userland/capsule_driver_vmmouse/src/setup.rs:40-44`](src/setup.rs#L40-L44 "no absolute pointer")).
4. Read one word; it must be the identity 0x3442554A, else DISABLE and fail ([`userland/capsule_driver_vmmouse/src/setup.rs:45-49`](src/setup.rs#L45-L49 "VERSION_ID")).
5. Last, REQUEST_ABSOLUTE, since the host then stops moving the PS/2 pointer ([`userland/capsule_driver_vmmouse/src/setup.rs:17-19`](src/setup.rs#L17-L19 "PS/2 pointer"), [`userland/capsule_driver_vmmouse/src/setup.rs:50`](src/setup.rs#L50 "REQUEST_ABSOLUTE")).

Steps 2 to 5 run on the shared bounded schedule, retried for at most 10000 ms; when every attempt fails the driver exits `EXIT_GAVE_UP` (6) ([`userland/capsule_driver_vmmouse/src/main.rs:51-53`](src/main.rs#L51-L53 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")).
The boot line names the backdoor version ([`userland/capsule_driver_vmmouse/src/say.rs:24-27`](src/say.rs#L24-L27 "backdoor version")).

## Poll loop and bounds

Each look reads STATUS, then one 4-word packet with DATA, for at most 16 packets, so a host that keeps the queue full cannot hold the driver in one look ([`userland/capsule_driver_vmmouse/src/constants.rs:50-52`](src/constants.rs#L50-L52 "PACKETS_PER_LOOK"), [`userland/capsule_driver_vmmouse/src/serve.rs:75-87`](src/serve.rs#L75-L87 "PACKET_WORDS")).
An empty queue sleeps 4 ms; a full look goes round at once ([`userland/capsule_driver_vmmouse/src/serve.rs:52-64`](src/serve.rs#L52-L64 "POLL_MS"), [`userland/capsule_driver_vmmouse/src/constants.rs:48-49`](src/constants.rs#L48-L49 "POLL_MS")).

A packet is flags and buttons, X, Y, wheel ([`userland/capsule_driver_vmmouse/src/packet.rs:38-53`](src/packet.rs#L38-L53 "parse")):

| Word | Meaning | Posted as |
|---|---|---|
| 0, bits 0x20, 0x10, 0x08 | left, right, middle | `INPUT_KIND_BUTTON_DOWN`/`UP` for each changed button, 1 left, 2 right, 3 middle |
| 0, bit 0x10000 clear | absolute packet | `INPUT_KIND_POINTER_ABS`, x and y scaled from 0..0xFFFF into 0..`INPUT_ABS_MAX`, once per new position |
| 0, bit 0x10000 set | relative packet, host grabbed the pointer | `INPUT_KIND_POINTER_REL`, Y negated so it counts down |
| 3, low byte | wheel, signed, toward the user +1 | `INPUT_KIND_WHEEL`, negated so a notch away is +1 |

Bits and range: [`userland/capsule_driver_vmmouse/src/constants.rs:38-46`](src/constants.rs#L38-L46 "RELATIVE_PACKET"). Posts go in order position or motion, wheel, then buttons; a post the ring refuses is dropped and the next packet carries the position anew ([`userland/capsule_driver_vmmouse/src/post.rs:17-20`](src/post.rs#L17-L20 "refuses"), [`userland/capsule_driver_vmmouse/src/post.rs:38-65`](src/post.rs#L38-L65 "input_abs_scale")).

## Loss and recovery

A refused call, a STATUS with the error half set, or a queue that is not a whole number of packets is the pointer lost ([`userland/capsule_driver_vmmouse/src/serve.rs:76-80`](src/serve.rs#L76-L80 "STATUS_ERROR")).
The driver then logs one line, sends DISABLE, and releases any held buttons, since no packet will ([`userland/capsule_driver_vmmouse/src/serve.rs:90-97`](src/serve.rs#L90-L97 "lose")).
It runs the bring-up sequence again every 1000 ms until it holds, then logs "pointer back" ([`userland/capsule_driver_vmmouse/src/constants.rs:53-54`](src/constants.rs#L53-L54 "RETRY_MS"), [`userland/capsule_driver_vmmouse/src/serve.rs:67-74`](src/serve.rs#L67-L74 "say::back")). The loop never exits.

## Privacy

The host learns that the guest enabled the absolute pointer and asked for absolute positions, and nothing else. The console lines name the backdoor version and nothing the host or the user did ([`userland/capsule_driver_vmmouse/src/say.rs:17-18`](src/say.rs#L17-L18 "nothing the")). Nothing is stored beyond the last position and buttons ([`userland/capsule_driver_vmmouse/src/post.rs:30-35`](src/post.rs#L30-L35 "buttons")).

## Images and testing

Built in by `nonos-capsule-driver-vmmouse`, carried by `microkernel-driver-vmmouse` and `microkernel-full-gui` ([`Cargo.toml:1008-1012`](../../Cargo.toml#L1008-L1012 "microkernel-driver-vmmouse"), [`Cargo.toml:1274-1314`](../../Cargo.toml#L1274-L1314 "microkernel-full-gui")).
`userland/vmmouse_proofs` includes every driver file by path and answers the backdoor with a model of QEMU vmmouse ([`userland/vmmouse_proofs/src/lib.rs:17-36`](../vmmouse_proofs/src/lib.rs#L17-L36 "shipping source")).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Explicit non-goals today

No RPC channel (no tools version, guest info, display hints, clipboard or shared folders), no host time, no interrupts (the PS/2 IRQ the host raises for each packet is left to the PS/2 driver), no relative mode request.
