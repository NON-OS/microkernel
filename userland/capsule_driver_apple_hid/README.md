# capsule_driver_apple_hid

## Role

`driver.apple_hid0` is the built-in keyboard and trackpad of an Apple silicon Mac. The kernel runs the transport to MTP, the coprocessor in front of both, and relays raw HID records ([input path](../../docs/apple/input-path.md)); this driver takes them with `MkAppleHidRead`, decodes them and posts keys and pointer events to the kernel input ring.
It holds no hardware and serves no IPC ops. It has never run on a Mac.

```text
MTP -- DockChannel --> kernel transport --> relay
                                             | MkAppleHidRead
                                             v
              input ring <-- MkInputEventPost -- driver.apple_hid0
```

## Why a capsule of its own

The USB keyboard driver is built around a controller: it waits for `driver.xhci0`, binds the ports that controller reports and leaves without one. A front end for a second transport there would hand every Mac keystroke to a process that also parses USB descriptors of whatever is plugged in. The key code itself is shared, not copied: the USB driver files are compiled here ([`hid/mod.rs`](src/hid/mod.rs#L28 "keyboard")), so layouts, codes and repeat are the same. So is the gesture engine of the I2C touchpad driver ([`input.rs`](src/input.rs#L25 "gesture")).

## What it does with a record

| Record | What happens |
|---|---|
| A descriptor with keys | The interface is kept, with keys of its own; one it had before is released first ([`describe`](src/interfaces.rs#L102 "describe")) |
| A descriptor with no key and no such pointer, or one that cannot be read | Counted, and the interface is not read |
| A descriptor of a pointer that moves, under a report ID, as that of the trackpad | The interface is a mouse from then on: moves and up to five buttons ([`Mouse::feed`](src/mouse.rs#L49 "feed")). Its first finger report ends that, as both would move the pointer ([`Trackpad::feed`](src/trackpad.rs#L56 "feed")) |
| The surface of the trackpad, a feature report the kernel asked it for | Its interface is read as the trackpad from then on; one that makes no sense leaves the trackpad off, said once ([`surface`](src/interfaces.rs#L118 "surface")) |
| A report of the trackpad | Read as multitouch, palms left out, then through the gesture engine: moves, the click, taps, a two-finger scroll ([`Pad::feed`](src/pad.rs#L57 "feed")). A press with two fingers is the right button for as long as it is held, palms and thumbs not counted ([`Press::post`](src/press.rs#L41 "post")). A tap within 300 ms of a typed key is a hand at rest and no click ([`fresh`](src/typing.rs#L45 "fresh")) |
| A bad report of the trackpad | Counted, and a click held comes up; no key is touched |
| A report of an interface kept | Read through its descriptor; letters and media keys are held apart ([`feed_as`](src/interface.rs#L59 "feed_as")). The I2C driver reads its keyboard with the same file, and what Fn and typing mean is added for this driver alone ([`Keyboard`](src/keyboard.rs#L26 "Keyboard")) |
| The Fn key, usage 3 of a vendor page, where the descriptor has one | With it, Backspace is Delete and the arrows are Page Up, Page Down, Home and End; without it, F10 to F12 are Mute, Volume Down and Volume Up. A key is what it went down as until it is up ([`apply`](src/layer.rs#L48 "apply")) |
| A report of any other interface, or under a report ID with no key | Counted, touches nothing |
| A record or report out of form or too short | Counted, every held key released ([`refuse`](src/interfaces.rs#L125 "refuse")) |

Every held key, and a click held, is also released when the sequence of the records shows one missing, before the next is read, and when the relay closes. A sequence that goes back is of a relay opened since: every interface is forgotten with its keys, as MTP describes them again ([`follow`](src/interfaces.rs#L90 "follow")).

## The loop

A turn takes up to 64 records, then repeats the held key when that is due, and idles 4 ms. A click let go in the last report of a touch comes up 40 ms after it ([`SETTLE_MS`](src/pad.rs#L30 "SETTLE_MS")) ([`turn`](src/turn.rs#L49 "turn")). With MTP down, or a read refused, it looks again every 500 ms and never gives up: the keyboard is built in.

The console hears that the transport came up, whether the trackpad is read, that it went down with the counts above, and the errno of a refused read ([`say.rs`](src/say.rs#L32 "opened")). It never hears a key, a report or when one came.

## Limits

- The trackpad is off without its firmware ([bringing it up](../../docs/apple/input-pad.md)), and no report of an M5 was read: the layout is that of earlier machines.
- A keyboard that reports a bit for each key, not six slots, is not read: `nonos_hid_decode` has no such layout.
- F1 to F9 are F keys with Fn and without it: nothing here acts on the pictures printed on them yet.
- That the keyboard of an M5 sends Fn and the top row this way is taken from Asahi Linux for earlier machines; no report of an M5 was read.
- The Caps Lock light is not driven: the relay carries records one way.
- A driver started again is given what each interface last said of itself ([`read_by`](../../src/arch/aarch64/apple/hid_relay.rs#L92 "read_by")); an interface whose records the kernel had no room to keep is not read until MTP is started again.

## Images

The aarch64 desktop carries it, under `nonos-capsule-driver-apple-hid` ([`mk/20-build.mk:1681`](../../mk/20-build.mk#L1681 "ARM_GUI")), and an x86_64 kernel does not compile with that feature. The kernel starts it where the device tree describes MTP ([`drivers_input.rs`](../../src/userspace/init/spawn_plan/drivers_input.rs#L45 "apple_hid_described")).

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
