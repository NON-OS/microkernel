# capsule_driver_apple_hid

## Role

`driver.apple_hid0` is the built-in keyboard of an Apple silicon Mac. The kernel runs the transport to MTP, the coprocessor in front of the keyboard, and relays raw HID records ([input path](../../docs/apple/input-path.md)); this driver takes them with `MkAppleHidRead`, decodes them and posts keys to the kernel input ring.
It holds no hardware and serves no IPC ops. It has never run on a Mac: nothing in the kernel starts MTP yet.

```text
MTP -- DockChannel --> kernel transport --> relay
                                             | MkAppleHidRead
                                             v
              input ring <-- MkInputEventPost -- driver.apple_hid0
```

## Why a capsule of its own

The USB keyboard driver is built around a controller: it waits for `driver.xhci0`, binds the ports that controller reports and leaves without one. A front end for a second transport there would hand every Mac keystroke to a process that also parses USB descriptors of whatever is plugged in. The key code itself is shared, not copied: the USB driver files are compiled here ([`hid/mod.rs`](src/hid/mod.rs#L28 "keyboard")), so layouts, codes and repeat are the same.

## What it does with a record

| Record | What happens |
|---|---|
| A descriptor with keys | The interface is kept, with keys of its own; one it had before is released first ([`describe`](src/interfaces.rs#L84 "describe")) |
| A descriptor with no key, as that of the trackpad, or one that cannot be read | Counted, and the interface is not read |
| A report of an interface kept | Read through its descriptor; letters and media keys are held apart ([`feed`](src/interface.rs#L52 "feed")) |
| A report of any other interface, or under a report ID with no key | Counted, touches nothing |
| A record or report out of form or too short | Counted, every held key released ([`refuse`](src/interfaces.rs#L96 "refuse")) |

Every held key is also released when the sequence of the records shows one missing, before the next is read, and when the relay closes. A sequence that goes back is of a relay opened since: every interface is forgotten with its keys, as MTP describes them again ([`follow`](src/interfaces.rs#L72 "follow")).

## The loop

A turn takes up to 64 records, then repeats the held key when that is due, and idles 4 ms ([`turn`](src/turn.rs#L49 "turn")). With MTP down, or a read refused, it looks again every 500 ms and never gives up: the keyboard is built in.

The console hears that the transport came up, that it went down with the counts above, and the errno of a refused read ([`say.rs`](src/say.rs#L25 "opened")). It never hears a key, a report or when one came.

## Limits

- A keyboard that reports a bit for each key, not six slots, is not read: `nonos_hid_decode` has no such layout.
- The Fn key is of a vendor page and is not read, so F1 to F12 and the keys Fn makes of others come as the keyboard sends them.
- The Caps Lock light is not driven: the relay carries records one way.
- A driver started again hears no descriptor until MTP is started again, as the one before it took them. Its reports are counted as unknown until then.

## Images

The aarch64 desktop carries it, under `nonos-capsule-driver-apple-hid` ([`ARM_GUI`](../../mk/20-build.mk#L1680 "ARM_GUI")), and an x86_64 kernel does not compile with that feature. The kernel starts it where the device tree describes MTP ([`drivers_input.rs`](../../src/userspace/init/spawn_plan/drivers_input.rs#L45 "apple_hid_described")).

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
