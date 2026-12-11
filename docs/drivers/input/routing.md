# Input: routing and privacy

Where `input_router` sends each event it drains from the kernel input ring,
the keys no focused window ever sees, and what no input driver keeps. How an
event gets to the ring is in [Input drivers](README.md).

## Routing

For a pointer event the router moves the cursor, sends the compositor the new
position, and asks the window manager `wm` which window is under the pointer.
Motion inside a window it already hovers is sent there without asking, for up
to 100 ms. Over no window it asks on every fourth motion only, which caps the
asks while the pointer crosses the desktop; the motion that leaves a window
asks at once, and a motion the count skipped is asked once the input stops,
so the window the pointer comes to rest over always gets it
(`userland/capsule_input_router/src/route/pointer/hover_motion.rs`). A
key press goes to the focused app, the window `wm` names as having focus. Its
release goes to the window that got the press, so a focus change while a key is
held cannot strand it (`route_keyboard`,
[`userland/capsule_input_router/src/route/keyboard.rs:24-55`](../../../userland/capsule_input_router/src/route/keyboard.rs#L24-L55 "route_keyboard")).

A process receives an event only when it has subscribed to that kind of event,
and the router keeps at most 64 subscriptions (`MAX_SUBSCRIBERS`,
[`userland/capsule_input_router/src/state/subscriptions/types.rs:21`](../../../userland/capsule_input_router/src/state/subscriptions/types.rs#L21 "MAX_SUBSCRIBERS")). Five
services may grab chosen kinds of event, so that those events go to them alone:
the boot splash, the setup wizard, the input probe, `desktop_shell` and the
installer. Any other sender is refused (`GRABBERS`,
`userland/capsule_input_router/src/route/grab_rule.rs`). Each is known by the
pid the registry gives its name, and those names are the image: no
capsule may register one at run time (`is_runtime_registrable`,
`src/services/registry/reserved.rs`).

A grab is decided in this order (`may_grab`, same file):

1. While the trusted band is up, only its holder may grab.
2. A grabber may grab while its window has focus, and `desktop_shell` while no
   window has focus. With no window manager answering, the name alone decides.
3. Over a focused window, `desktop_shell` may also grab while the last key-down of the user or press went to it. The router keeps that record itself, from what
   it delivered (`route/recent.rs`). A capsule can't report input of its own
   into it.
   - The rule covers a menu the shell opens on a click over a focused app: the
     menu takes Esc and the click that closes it, and the app keeps focus.
   - The next key or press delivered to a window ends that. A press that is not
     delivered counts for nobody. Motion doesn't count.
   - It is checked when the grab is asked for. A grab already held lasts until
     the shell releases it.

The shell closes its menus on Esc, on the next click, and when focus moves to
another window.

Four groups of keys never reach the focused window:

- Ctrl+Alt+Esc goes to `desktop_shell`, which brings Process Manager forward to
  end a window that misbehaves (`is_reserved_chord`,
  [`userland/capsule_input_router/src/route/chord.rs:50-52`](../../../userland/capsule_input_router/src/route/chord.rs#L50-L52 "is_reserved_chord")).
- Ctrl+Alt+T goes to `desktop_shell` over focus, which brings the Terminal
  forward or opens it (`is_terminal_chord` in the same file). It is not
  reserved: a grab or the trusted hold takes it like any key.
- Alt+Tab, and Shift+Alt+Tab, go to `desktop_shell` over focus the same way,
  which moves focus to the next or the previous window and shows the switcher
  (`is_switch_chord` in the same file). Tab alone and Ctrl+Tab stay the
  those of window.
- Mute, Volume Down, Volume Up and Power go to `desktop_shell` whatever has
  focus (`is_shell_key`,
  [`userland/capsule_input_router/src/route/shell_keys.rs:42-44`](../../../userland/capsule_input_router/src/route/shell_keys.rs#L42-L44 "is_shell_key")).
  [Audio](../audio.md#volume-and-the-volume-keys) says what the volume keys do.
  The Power key, from a keyboard or from the [ACPI power
  button](../platform-acpi-power-button.md#the-power-button), asks `Power off and
  wipe memory?`, and Power Off sends `power.off` to capsule_power, which runs the
  wiped shutdown ([`userland/capsule_desktop_shell/src/server/handlers/power_off.rs:33`](../../../userland/capsule_desktop_shell/src/server/handlers/power_off.rs#L33 "ask"),
  [`userland/capsule_power/src/off/mod.rs:38`](../../../userland/capsule_power/src/off/mod.rs#L38 "requested")).

## Privacy

No input driver writes a key to disk or to a log. The one exception for pointer
data is the touchpad driver: when it holds the Debug capability it writes the
first 16 bytes of each of its first six raw reports to the console, so a decode
can be checked against the wire (`frame_dumps`,
`userland/capsule_driver_i2c_hid/src/input/poll/read_frame.rs:55-58`).
`input_router` is granted IPC, Memory and InputConsumer and nothing else, so it
cannot write to the serial console (`CAPSULE_REQUIRED_CAPS`,
[`userland/capsule_input_router/Capsule.mk:17-20`](../../../userland/capsule_input_router/Capsule.mk#L17-L20 "CAPSULE_REQUIRED_CAPS")).

The kernel makes `driver.ps2_kbd0`, `driver.usb_hid0` and `driver.i2c_hid0`
[held endpoints](../../overview/glossary-hardware-broker.md#held-endpoint) with an empty sender
list, so no capsule can ask a keyboard driver for keys (`KERNEL_ONLY`,
[`src/services/registry/held_table.rs:32-34`](../../../src/services/registry/held_table.rs#L32-L34 "KERNEL_ONLY")).

The capability rules above close two gaps an earlier rule left. `Irq` no
longer admits a post, so the AHCI, HD Audio, Intel Wi-Fi, NVMe, virtio-blk and
xHCI drivers, whose manifests ask for it, cannot forge input; the I2C
controller driver no longer asks for it, as its engine polls
(`CAPSULE_REQUIRED_CAPS`, [`userland/capsule_driver_i2c_pci/Capsule.mk:18`](../../../userland/capsule_driver_i2c_pci/Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")).
And the three input drivers, which hold `InputSource`, cannot drain the ring:
that takes `InputConsumer`, which `input_router` alone holds, with no
`InputSource`, and the static checks and the seal refuse it in any other
capsule ([`userland/capsule_input_router/Capsule.mk:16-19`](../../../userland/capsule_input_router/Capsule.mk#L16-L19 "InputSource"); `can_input_consumer`,
[`src/capabilities/token/types/authority_broker.rs:64-67`](../../../src/capabilities/token/types/authority_broker.rs#L64-L67 "can_input_consumer");
`scripts/check_input_drain_cap.py`).

## See also

- [Input drivers](README.md)
- [Input: layouts and limits](layouts.md)
- [Audio](../audio.md)
- [Platform: the power button](../platform-acpi-power-button.md#the-power-button)
