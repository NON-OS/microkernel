# Keyboard layouts

Which keyboard layouts NONOS has, how to choose one at first boot, how to switch while you type, and how PS/2 and USB keyboards apply them.

## The six layouts

NONOS resolves keys for six layouts. The table holds every one there is:

| Setup row | Name in setup | Short name | What differs from US |
|---|---|---|---|
| 1 | `US QWERTY` | `us` | The base layout. The extra key an ISO keyboard has beside left Shift gives nothing. |
| 2 | `UK` | `uk` | `"` and `@` swap, `£` on 3, `#` and `~` beside Enter. AltGr gives `€` on 4. |
| 3 | `German` | `de` | QWERTZ: Y and Z swap. Umlauts and `ß` on their German keys. AltGr gives `@` on Q, `€` on E, and the brackets and braces on 7 to 0. |
| 4 | `French AZERTY` | `fr` | A and Q swap, Z and W swap, M sits right of L, digits need Shift. AltGr gives `@` on 0, `€` on E, and the brackets on the number row. |
| 5 | `Italian` | `it` | Accented vowels right of P and L. AltGr gives `@` and `#` right of L, `€` on E, and the brackets right of P. |
| 6 | `Spanish` | `es` | `ñ` right of L, inverted punctuation beside the digits. AltGr gives `@` on 2, `#` on 3 and `€` on E. |

The right `Alt` key is AltGr on every layout but US. AltGr over a key with nothing on its third level gives the ordinary character.

The policy store label list also names `US Dvorak`, `Russian`, `Japanese` and `Chinese`. No key table exists for them, so setup does not offer them, and a driver that is told one keeps the layout it has.

Known limits of the key tables:

- On the German layout, Caps Lock does not capitalise an umlaut. Shift does.

## Accents

The accent keys of the German, French and Spanish layouts are dead keys: press the accent, then the letter, and the letter is typed with the accent on it. Nothing is typed when you press the accent key itself.

| Layout | Key | Accent | With Shift |
|---|---|---|---|
| German | left of 1 | `^` | (`°`, not an accent) |
| German | right of ß | `´` | `` ` `` |
| French | right of P | `^` | `¨` |
| Spanish | right of P | `` ` `` | `^` |
| Spanish | right of Ñ | `´` | `¨` |

- `^` then `e` types `ê`, and `Shift` held for the letter types `Ê`. Shift can be pressed after the accent key.
- The accent goes on `a`, `e`, `i`, `o` and `u` (and `´` and `¨` on `y`).
- `Space` after the accent, or the accent key pressed twice, types the accent on its own.
- Any other key after the accent drops the accent and types as usual: `^` then `x` types `x`. `Enter`, `Backspace` and the arrows do the same.

These letters reach Linux apps too, as every Latin-1 letter does.


The first screen of setup is `Keyboard`, which asks `Which layout do your keys follow?`.

1. Move to a layout with `Up` and `Down`, or press its digit, `1` to `6`.
2. Press `Enter`.

The layout takes effect the moment you leave that step, not at the end of setup. The name and the Wi-Fi passphrase you type later in setup are typed in the layout you chose.

On an amnesic boot, setup asks again at every boot. On a system installed to a disk, the choice is kept with the other answers of setup.

## Switching while you type

`Ctrl+Alt+Space` moves to the next layout, in the order `us`, `uk`, `de`, `fr`, `es`, `it`, then back to `us`. The keyboard driver takes the chord itself, so no app ever sees it as input.

- The switch lasts until the next one, or until the layout stored in the policy store changes.
- Each keyboard driver keeps its own switch. A layout chosen with the chord on a PS/2 keyboard does not change a USB keyboard plugged into the same machine, and the other way round.
- No notice appears on screen. The driver writes the short name of the new layout only to its debug channel.

Settings has no keyboard layout row in this release, and setup is the only program that writes the layout to the policy store. On an installed system, each boot starts with the layout chosen at setup, and this release has no way to change that choice afterwards. Use the chord after each boot instead.

## How keyboards apply the layout

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    ps2["PS/2 keyboard"] --> capsule_driver_ps2_input
    usb["USB keyboard"] --> capsule_driver_usb_hid
    policy["policy store"] --> capsule_driver_ps2_input
    policy --> capsule_driver_usb_hid
    capsule_driver_ps2_input --> nonos_keymap
    capsule_driver_usb_hid --> nonos_keymap
    nonos_keymap --> router["input router"]
    router --> app["focused window"]
```

The layout is resolved in the keyboard driver and nowhere else. The PS/2 driver, `capsule_driver_ps2_input`, serves the keyboard behind the i8042 controller. The USB driver, `capsule_driver_usb_hid`, serves keyboards of the USB HID class, interface class 0x03. Both resolve every key through the same crate, `nonos_keymap`, so the two kinds of keyboard agree on every layout, Shift and AltGr state.

Each driver asks the [policy store](../overview/glossary-peer-list.md#policy-store) for the `Keyboard layout` field on a key press, at most once a second. The input router and the focused window then receive the final character. No app applies a layout of its own, so the Terminal, Settings, the browser and Linux programs all type the same characters.

The release of a key is sent with the same code as its press, even when Shift was let go in between, so a held key never sticks in an app that tracks held keys.

The PS/2 keyboard with its layouts: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## Where this comes from

The code behind each section, at the commit in the footer.

- The six layouts
  - The six layouts: `Layout` in [`userland/nonos_keymap/src/layout.rs:21-28`](../../userland/nonos_keymap/src/layout.rs#L21-L28 "Layout").
  - The six setup rows: `POLICY_LAYOUTS` in [`userland/nonos_keymap/src/policy.rs:28`](../../userland/nonos_keymap/src/policy.rs#L28 "POLICY_LAYOUTS").
  - Right `Alt` as AltGr: `MOD_ALTGR` in [`userland/capsule_driver_ps2_input/src/keymap/modifiers.rs:29-31`](../../userland/capsule_driver_ps2_input/src/keymap/modifiers.rs#L29-L31 "MOD_ALTGR"), and `ALTGR_MASK` in [`userland/capsule_driver_usb_hid/src/hid/keymap/resolve.rs:24-26`](../../userland/capsule_driver_usb_hid/src/hid/keymap/resolve.rs#L24-L26 "ALTGR_MASK").
  - The labels with no key table: `KEYBOARD_LAYOUT_LABELS` in [`userland/policy_proto/src/keyboard_layout_labels.rs:17-28`](../../userland/policy_proto/src/keyboard_layout_labels.rs#L17-L28 "KEYBOARD_LAYOUT_LABELS").
  - Caps Lock leaves an umlaut lowercase: the note above `letter` in [`userland/nonos_keymap/src/tables/de.rs:27-29`](../../userland/nonos_keymap/src/tables/de.rs#L27-L29 "letter").
- Accents
  - The accent keys: `dead(Accent::...)` in the `symbol` tables of `userland/nonos_keymap/src/tables/de.rs`, `fr.rs` and `es.rs`.
  - The letters each accent makes, and Space: `compose` in `userland/nonos_keymap/src/dead.rs`.
  - The accent held for the next key, Shift waited through, a repeat of the letter: `dead_press` and `accented` in `userland/nonos_keymap/src/held.rs`.
- Choosing a layout at first boot
  - The keys of the step: `on_key` in [`userland/capsule_setup_wizard/src/render/screens/keyboard.rs:51-64`](../../userland/capsule_setup_wizard/src/render/screens/keyboard.rs#L51-L64 "on_key"), and `list_nav` in [`userland/capsule_setup_wizard/src/server/step.rs:43-45`](../../userland/capsule_setup_wizard/src/server/step.rs#L43-L45 "list_nav").
  - The layout written as you leave the step: `write_on_advance` in [`userland/capsule_setup_wizard/src/render/screens/keyboard_live.rs:13-22`](../../userland/capsule_setup_wizard/src/render/screens/keyboard_live.rs#L13-L22 "write_on_advance").
- Switching while you type
  - The cycle order: `Layout::next` in [`userland/nonos_keymap/src/layout.rs:55-57`](../../userland/nonos_keymap/src/layout.rs#L55-L57 "next").
  - The switch of each driver, and the debug line: `LAYOUT_INDEX` and `cycle` in [`userland/capsule_driver_usb_hid/src/hid/active.rs:43-52`](../../userland/capsule_driver_usb_hid/src/hid/active.rs#L43-L52 "cycle").
  - No keyboard layout row in Settings: `ALL_FIELDS` in [`userland/capsule_settings/src/settings/schema/all_fields.rs:24-41`](../../userland/capsule_settings/src/settings/schema/all_fields.rs#L24-L41 "ALL_FIELDS").
- How keyboards apply the layout
  - USB interface class 0x03: `CLASS_HID` in [`userland/capsule_driver_usb_hid/src/descriptors/types.rs:27`](../../userland/capsule_driver_usb_hid/src/descriptors/types.rs#L27 "CLASS_HID").
  - The policy store asked at most once a second: `POLICY` in [`userland/capsule_driver_ps2_input/src/keymap/active.rs:31`](../../userland/capsule_driver_ps2_input/src/keymap/active.rs#L31 "POLICY").
  - A release sent with the code of its press: `HeldKeys` in [`userland/nonos_keymap/src/held.rs:38`](../../userland/nonos_keymap/src/held.rs#L38 "HeldKeys").
  - Host tests that check the tables and the held-key rule, and passed on 2026-12-21: `userland/input_proofs` (`layout_tests.rs`, `held_keys_tests.rs`), 216 tests, and `userland/ps2_input_proofs`, 66 tests.

## See also

- [Settings](settings.md)
- [The desktop](desktop.md)
- [First boot](../install/first-boot.md)
- [PS/2 keyboard and mouse](../drivers/input/ps2.md)
- [USB HID](../drivers/usb/hid.md)
