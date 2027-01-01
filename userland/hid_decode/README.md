# nonos_hid_decode

HID input decoding with no transport: report descriptor layouts, report and
boot-protocol decoding, usage to keycode, the key repeat clock, and the
multitouch reports of an Apple trackpad behind MTP. It is
`no_std` with `alloc` and has no dependencies ([`Cargo.toml`](Cargo.toml)).
`capsule_driver_usb_hid`, `capsule_driver_bt_usb` and `capsule_driver_apple_hid`
link it; `usb_proofs` and `input_proofs` test it. A front end hands it descriptor and report bytes from
any bus and posts the events it returns ([`src/lib.rs:30`](src/lib.rs#L30 "boot_report")).

## What it holds

| Module | Role |
|---|---|
| [`report`](src/report/parse.rs#L31 "parse") | walks a report descriptor (HID 1.11, 6.2.2) into the layout of the first keyboard, media key and pointer collections |
| [`report::limits`](src/report/limits.rs#L28 "MAX_ITEMS") | hard bounds: 512 items, depth 8, 4 pushes, 32 usages, 8 report IDs, 2048 bits a report, 2048 bytes for a trackpad ([`parse_trackpad`](src/report/parse.rs#L36 "parse_trackpad")); past any, the descriptor is refused whole |
| [`pad`](src/pad/parse.rs#L31 "STACK") | gamepad layouts and their reports; axes scaled to -32767..32767, the hat 0 to 7 or -1 |
| [`boot_report`](src/boot_report.rs#L24 "BootReport"), [`key_changes`](src/key_changes.rs#L33 "key_changes") | the 8-byte boot keyboard report, and the keys one report presses and releases |
| [`mouse_report`](src/mouse_report.rs#L26 "MOUSE_BUTTONS"), [`button_changes`](src/button_changes.rs#L23 "button_changes") | the boot mouse report, and the buttons that changed |
| [`usage_keycode`](src/usage_keycode/map.rs#L30 "usage_keycode"), [`us_base`](src/us_base.rs#L20 "us_base") | usage to the PS/2 keycode table, and the US base character |
| [`repeat`](src/repeat/timing.rs#L20 "DELAY_MS") | key repeat for USB keyboards: 500 ms delay, 33 ms rate, a repeat bounded at 30 s |
| [`apple_pad`](src/apple_pad/report.rs#L52 "parse") | the multitouch report of an Apple trackpad, read whole or refused; the [range](src/apple_pad/surface.rs#L43 "parse") the pad gives; which contact is a [palm](src/apple_pad/palm.rs#L33 "is_palm"); one touch [sample](src/apple_pad/track.rs#L51 "step") for a gesture engine from each report |

A USB boot keyboard reports only changes, so the driver repeats a held key
itself; a PS/2 keyboard repeats on its own ([`src/repeat/mod.rs`](src/repeat/mod.rs#L26 "due")).

## Run it

The crate has no tests of its own: `cargo test` on it ran 0 tests on
2026-12-14. Its proofs live in `usb_proofs`, which re-exports `report`, `pad`,
`mouse_report` and `usage_keycode` ([`../usb_proofs/src/hid/mod.rs`](../usb_proofs/src/hid/mod.rs#L23 "button_changes")),
and in `input_proofs` for the keycode map and repeat
([`../input_proofs/src/lib.rs`](../input_proofs/src/lib.rs#L32 "usb_usage_keycode")) and
for `apple_pad` ([`apple_pad_report_tests.rs`](../input_proofs/src/apple_pad_report_tests.rs)).

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/usb_proofs/Cargo.toml
```

## Limits

A bitmap (n-key rollover) keyboard is not read
([`src/report/keys.rs`](src/report/keys.rs#L25 "KEYBOARD_PAGE")). Output and
Feature items are bounded but not read. No report of
the M5 has been read with `apple_pad`: its layout is the one Asahi Linux reads on
earlier machines, and the size it takes for a palm is that of libinput for
earlier laptops ([`palm.rs`](src/apple_pad/palm.rs#L31 "LONGEST_FINGER")). The gamepad item walk cites HID 1.11
as recalled and unverified ([`src/pad/items.rs`](src/pad/items.rs#L21 "Item")).
See [USB HID](../../docs/drivers/usb/hid.md) and [layouts](../../docs/drivers/input/layouts.md).
