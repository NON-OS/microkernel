# I2C-HID touchpads: the pad

What `driver.i2c_hid0` does once it has found the HID descriptor of a touchpad: wakes
the pad, reads its reports, and turns them into pointer events. How it finds
the pad: [I2C-HID touchpads: finding the pad](i2c-hid-finding.md).

## Waking the pad

Once the 30-byte HID descriptor reads, the driver (`reprobe`,
[`userland/capsule_driver_i2c_hid/src/setup/run.rs:45-63`](../../../userland/capsule_driver_i2c_hid/src/setup/run.rs#L45-L63 "reprobe")):

1. Sends SET_POWER ON, once more 1 ms later if the pad does not acknowledge it,
   then waits 60 ms (`POWER_ON_MS`,
   [`userland/capsule_driver_i2c_hid/src/hid/power/settle.rs:23-26`](../../../userland/capsule_driver_i2c_hid/src/hid/power/settle.rs#L23-L26 "POWER_ON_MS")). Then it
   sends RESET and reads the input register every 5 ms for up to one second for
   the empty report a reset device sends, holding an early answer to at least
   100 ms (`RESET_TIMEOUT_MS`,
   [`userland/capsule_driver_i2c_hid/src/hid/power/await_reset.rs:33-35`](../../../userland/capsule_driver_i2c_hid/src/hid/power/await_reset.rs#L33-L35 "RESET_TIMEOUT_MS")).
2. Reads the report descriptor, at most 1024 bytes, three times 20 ms apart if
   it has to (`REPORT_DESC_ATTEMPTS`,
   [`userland/capsule_driver_i2c_hid/src/setup/report_desc.rs:27`](../../../userland/capsule_driver_i2c_hid/src/setup/report_desc.rs#L27 "REPORT_DESC_ATTEMPTS")).
3. Sets the Precision Touchpad input mode to 3 and the surface and button
   switches on, writing a feature report only when a bit differs
   (`INPUT_MODE_TOUCHPAD`,
   [`userland/capsule_driver_i2c_hid/src/hid/input_mode/configure.rs:31-57`](../../../userland/capsule_driver_i2c_hid/src/hid/input_mode/configure.rs#L31-L57 "INPUT_MODE_TOUCHPAD")).

## Reading reports

The transfer engine polls the controller, and the touchpad interrupt line is
routed to neither I2C capsule. `driver.gpio0` owns the GPIO controller and
reports the line on every poll while it stays asserted; `driver.i2c_pci0` asks
it whether the line rang since the last look and answers `OP_GPIO_DOORBELL` with
that (`handle`,
[`userland/capsule_driver_i2c_pci/src/server/handlers/doorbell.rs:41-56`](../../../userland/capsule_driver_i2c_pci/src/server/handlers/doorbell.rs#L41-L56 "handle")).
`driver.gpio0` drives the pins of an AMD bank. An Intel PCH controller has no
placed pins since the originality audit (F 46): `driver.gpio0` refuses every pin
on it, so the HID driver reads on a timer there (`unplaced`,
[`userland/capsule_driver_gpio/src/ctl.rs:37-48`](../../../userland/capsule_driver_gpio/src/ctl.rs#L37-L48 "unplaced")).

`driver.i2c_hid0` trusts the doorbell once it has rung. It then reads only when
the line is active, and falls back to timed reads after 2500 quiet turns, or for
good when the controller has no doorbell to offer (`DOORBELL_TRUST_CYCLES`,
`userland/capsule_driver_i2c_hid/src/server/runner/run.rs:35-37`). Its loop
waits 2 ms for a request each turn (`RECV_TIMEOUT_MS`,
`userland/capsule_driver_i2c_hid/src/server/runner/run.rs:26`).

A pad in touchpad mode sends absolute contacts, which go through the gesture
decoder. A pad that only sends a mouse report is decoded as a relative mouse
with up to five buttons (`publish`,
[`userland/capsule_driver_i2c_hid/src/input/publish.rs:25-49`](../../../userland/capsule_driver_i2c_hid/src/input/publish.rs#L25-L49 "publish")).

## Gestures

| Gesture | What it does | Source |
|---|---|---|
| One finger moves | Relative cursor motion with speed-dependent gain, capped at 36 units per report | `MOTION_CAP`, [`userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs:34`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs#L34 "MOTION_CAP") |
| Tap | Left click when the finger lifts within 40 reports and moved less than a sixteenth of the pad, and no clickpad press was held or posted during the touch | `TAP_MAX_FRAMES`, [`userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs:43-44`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs#L43-L44 "TAP_MAX_FRAMES"); [`userland/capsule_driver_i2c_hid/src/input/gesture/tap.rs:45`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/tap.rs#L45 "was_button") |
| Clickpad press | Left button, after two reports agree | `on_touch`, [`userland/capsule_driver_i2c_hid/src/input/gesture/on_touch.rs:24-46`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/on_touch.rs#L24-L46 "on_touch") |
| Two fingers tap | Right click when both lift within the tap bound having scrolled no notch, and no clickpad press was held or posted during the touch | `two_begin`, [`userland/capsule_driver_i2c_hid/src/input/gesture/two_tap.rs:33`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/two_tap.rs#L33 "was_button") |
| Two fingers move | Scroll, one wheel notch per 1/32 of the pad height, traditional direction | `SCROLL_NOTCHES_PER_PAD`, [`userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs:49-53`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs#L49-L53 "SCROLL_NOTCHES_PER_PAD") |
| Palm | A contact the pad marks not confident stops all motion until every finger lifts | `palm`, [`userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs:49-56`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs#L49-L56 "SCROLL_NOTCHES_PER_PAD") |

Both a tap and a clickpad press post button 1, and a two-finger tap button 2 (`publish_touch`,
[`userland/capsule_driver_i2c_hid/src/input/publish_touch.rs:29-46`](../../../userland/capsule_driver_i2c_hid/src/input/publish_touch.rs#L29-L46 "publish_touch")). In touchpad
mode there is no three-finger gesture and no pinch. Natural
scrolling is a constant in the source, off, and not a setting (`NATURAL_SCROLL`,
[`userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs:56`](../../../userland/capsule_driver_i2c_hid/src/input/gesture/tuning.rs#L56 "NATURAL_SCROLL")).

## See also

- [I2C-HID touchpads](i2c-hid.md)
- [Input drivers](README.md)
- [Platform: GPIO and pinctrl](../platform.md)
