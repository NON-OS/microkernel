# capsule_drives

## Role

The drive service, the `drives` service. It watches for the USB stick
someone plugged in, decides what may be done to it, and answers Files with
the card it draws for it: the stick's name, its size and format, a line
when it is not opened or not written, and Eject. The rules are
[`nonos_drives`](../nonos_drives/README.md); this capsule is its IPC loop
and the kernel calls under it.

```text
Files (sidebar card, Eject)
        |  NODR requests, service:4456:drives
        v
capsule_drives -- watch, look, words, eject (nonos_drives)
        |
        |  the kernel's calls for the stick (none granted yet)
        v
driver.usb_msc0, through the kernel block layer
```

## Endpoint and authority

| Item | Value |
|---|---|
| Service endpoint | `service:4456:drives` ([`Capsule.mk`](Capsule.mk)) |
| Reply endpoint | `reply:4457:endpoint.drives.reply` |
| Capabilities | `0x18`: IPC and Memory |
| Images | development only (`CAPSULE_DEV_ONLY`): the dev profile names `nonos-capsule-drives`, and the seal enrols it for that image alone |

The kernel grants no process a right to a plugged-in stick yet. A capsule
that makes a call its manifest does not allow is ended rather than refused
([`src/syscall/contract/deny/verdict.rs`](../../src/syscall/contract/deny/verdict.rs)),
so this service makes no stick call at all: each answers that it has no
right ([`src/kernel_stick.rs`](src/kernel_stick.rs)), and the card Files
draws says "USB drives can't be opened on this build yet" and offers
nothing.

## Loop

`MkIpcRecvFrom` on port 4456, waiting at most 100 ms, so the watch, which
looks for the stick every 500 ms, is never later than that; `MkIpcReply`
answers the sender ([`src/runner.rs`](src/runner.rs)).

## Wire

A 16-byte header, magic `NODR`, version 1, op, request id and body
length; op 1 asks for the card, op 2 ejects and answers the card after.
The layout is in
[`nonos_drives/src/wire.rs`](../nonos_drives/src/wire.rs).

## In a release image

A release image carries no drive service, so Files finds none and draws no
stick card. The kernel spawns this one only in a development image
([`src/userspace/init/spawn_plan/drives.rs`](../../src/userspace/init/spawn_plan/drives.rs)).
