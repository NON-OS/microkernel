# Input: layouts and limits

The keyboard layouts the input drivers apply themselves, and what the input
path does not do. How an event travels and which driver handles which device is
in [Input drivers](README.md); how it is checked, in [Input: how it is
checked](checks.md).

## Keyboard layouts

The keyboard drivers turn a key into its final character themselves, because
nothing downstream applies Shift or a layout. The PS/2 driver keeps the active
layout in `LAYOUT_INDEX`
([`userland/capsule_driver_ps2_input/src/keymap/active.rs:28`](../../../userland/capsule_driver_ps2_input/src/keymap/active.rs#L28 "LAYOUT_INDEX")), and the USB HID
driver has the same `cycle`
([`userland/capsule_driver_usb_hid/src/hid/active.rs:43`](../../../userland/capsule_driver_usb_hid/src/hid/active.rs#L43 "cycle")).

Both use the tables in `nonos_keymap`: US, UK, German, French AZERTY, Spanish
and Italian (`Layout`, [`userland/nonos_keymap/src/layout.rs:21-28`](../../../userland/nonos_keymap/src/layout.rs#L21-L28 "Layout")). Setup
offers exactly these six (`POLICY_LAYOUTS`,
[`userland/nonos_keymap/src/policy.rs:28`](../../../userland/nonos_keymap/src/policy.rs#L28 "POLICY_LAYOUTS")). A layout index with no table maps to
nothing, and the driver keeps the layout it has (`from_policy`,
[`userland/nonos_keymap/src/policy.rs:32-42`](../../../userland/nonos_keymap/src/policy.rs#L32-L42 "from_policy")).

The drivers read the layout from the [policy
store](../../overview/glossary-peer-list.md#policy-store) at each key press, so a layout
chosen in setup applies to the very next key; a store that does not answer within
20 ms is not asked again for a second (`POLICY`,
[`userland/capsule_driver_ps2_input/src/keymap/active.rs:31`](../../../userland/capsule_driver_ps2_input/src/keymap/active.rs#L31 "POLICY")). Ctrl+Alt+Space
moves to the next layout in the order above, and the driver consumes that chord,
so no application sees it (`layout_chord`,
[`userland/capsule_driver_ps2_input/src/poll/chord.rs:37-48`](../../../userland/capsule_driver_ps2_input/src/poll/chord.rs#L37-L48 "layout_chord")). [Keyboard
layouts](../../using/keyboard-layouts.md) is the guide for people at the
keyboard.

## What is not there

- Each key gives one code (`resolve`, `userland/nonos_keymap/src/resolve.rs`).
  The accent keys of the German, French and Spanish layouts give a dead code,
  which `HeldKeys` holds and puts on the next letter before anything is posted
  (`userland/nonos_keymap/src/dead.rs`, `held.rs`), so every driver composes
  the same way. There are no other compose sequences and no input method
  editor.
- Num Lock is not applied. The PS/2 driver lights its LED, on from start, but a
  keypad key always posts its own code, so the keypad always types digits
  (`character`, [`userland/capsule_driver_ps2_input/src/keymap/keypad.rs:43-48`](../../../userland/capsule_driver_ps2_input/src/keymap/keypad.rs#L43-L48 "character")).
- I2C touchscreens are left out of the device table the kernel builds from the
  ACPI tables (`register_acpi_i2c`,
  [`src/hardware/broker/acpi_i2c/register.rs:41-56`](../../../src/hardware/broker/acpi_i2c/register.rs#L41-L56 "register_acpi_i2c")).
- A touchpad on the PS/2 aux port works as a plain PS/2 mouse, without the
  protocol of its vendor. See [PS/2 pointer](ps2-pointer.md).
- An I2C touchpad in touchpad mode gives no right click. See [I2C-HID
  touchpads](i2c-hid.md).
- The Mute and volume keys of a USB keyboard are read from the keyboard usage page
  only (`KEYCODE_MUTE`,
  [`userland/hid_decode/src/usage_keycode/map.rs:61-66`](../../../userland/hid_decode/src/usage_keycode/map.rs#L61-L66 "KEYCODE_MUTE")). Media
  keys sent on a consumer control interface are not read, since the USB HID
  driver binds the boot keyboard interface alone.

## See also

- [Input drivers](README.md)
- [Input: how it is checked](checks.md)
- [PS/2 keyboard and mouse](ps2.md)
- [I2C-HID touchpads](i2c-hid.md)
- [USB keyboards and mice](../usb/hid.md)
- [Keyboard layouts](../../using/keyboard-layouts.md)
