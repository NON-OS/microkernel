# Driver capsules: display, input and audio

The 15 driver capsules for what a person sees, touches and hears: display adapters, keyboards and pointers, and sound. The kernel holds each display driver to the compositor, each input driver to no capsule at all, and each playback driver to the audio server, so no app reaches the screen, the keys or the speakers past the services that own them ([`src/services/registry/held.rs:53-58`](../../src/services/registry/held.rs#L53-L58 "callers_of")). Part of [Driver capsules and images](driver-capsules.md).

## The drivers

| Capsule | Device class | Feature | In `microkernel-full-gui` | README |
|---|---|---|---|---|
| `capsule_driver_virtio_gpu` | Display: virtio GPU | [`nonos-capsule-driver-virtio-gpu`](../../Cargo.toml#L296 "nonos-capsule-driver-virtio-gpu") | [yes, from `microkernel-desktop-offline`](../../Cargo.toml#L1181 "nonos-capsule-driver-virtio-gpu") | [README](../../userland/capsule_driver_virtio_gpu/README.md) |
| `capsule_driver_vmware_svga` | Display: VMware SVGA II | [`nonos-capsule-driver-vmware-svga`](../../Cargo.toml#L321 "nonos-capsule-driver-vmware-svga") | [yes](../../Cargo.toml#L1301 "nonos-capsule-driver-vmware-svga") | [README](../../userland/capsule_driver_vmware_svga/README.md) |
| `capsule_driver_bga` | Display: Bochs adapter | [`nonos-capsule-driver-bga`](../../Cargo.toml#L325 "nonos-capsule-driver-bga") | [yes](../../Cargo.toml#L1287 "nonos-capsule-driver-bga") | [README](../../userland/capsule_driver_bga/README.md) |
| `capsule_driver_intel_display` | Display: Intel display engine | [`nonos-capsule-driver-intel-display`](../../Cargo.toml#L326 "nonos-capsule-driver-intel-display") | no | [README](../../userland/capsule_driver_intel_display/README.md) |
| `capsule_driver_bootfb` | Display: boot framebuffer | none ([`Capsule.mk`](../../userland/capsule_driver_bootfb/Capsule.mk#L34 "CAPSULE_NOT_IN_IMAGE")) | no | [README](../../userland/capsule_driver_bootfb/README.md) |
| `capsule_driver_ps2_input` | Input: i8042 keyboard, mouse | [`nonos-capsule-driver-ps2-input`](../../Cargo.toml#L298 "nonos-capsule-driver-ps2-input") | [yes, from `microkernel-desktop-offline`](../../Cargo.toml#L1182 "nonos-capsule-driver-ps2-input") | [README](../../userland/capsule_driver_ps2_input/README.md) |
| `capsule_driver_usb_hid` | Input: USB HID | [`nonos-capsule-driver-usb-hid`](../../Cargo.toml#L301 "nonos-capsule-driver-usb-hid") | [yes, from `microkernel-desktop-offline`](../../Cargo.toml#L1184 "nonos-capsule-driver-usb-hid") | [README](../../userland/capsule_driver_usb_hid/README.md) |
| `capsule_driver_i2c_hid` | Input: HID over I2C | [`nonos-capsule-driver-i2c-hid`](../../Cargo.toml#L310 "nonos-capsule-driver-i2c-hid") | [yes](../../Cargo.toml#L1319 "nonos-capsule-driver-i2c-hid") | [README](../../userland/capsule_driver_i2c_hid/README.md) |
| `capsule_driver_spi_hid` | Input: HID over SPI | [`nonos-capsule-driver-spi-hid`](../../Cargo.toml#L335 "nonos-capsule-driver-spi-hid") | no | [README](../../userland/capsule_driver_spi_hid/README.md) |
| `capsule_driver_virtio_input` | Input: virtio | [`nonos-capsule-driver-virtio-input`](../../Cargo.toml#L299 "nonos-capsule-driver-virtio-input") | [yes](../../Cargo.toml#L1300 "nonos-capsule-driver-virtio-input") | [README](../../userland/capsule_driver_virtio_input/README.md) |
| `capsule_driver_vmmouse` | Input: VMware absolute pointer | [`nonos-capsule-driver-vmmouse`](../../Cargo.toml#L352 "nonos-capsule-driver-vmmouse") | [yes](../../Cargo.toml#L1310 "nonos-capsule-driver-vmmouse") | [README](../../userland/capsule_driver_vmmouse/README.md) |
| `capsule_driver_hda` | Audio: Intel HD Audio | [`nonos-capsule-driver-hda`](../../Cargo.toml#L349 "nonos-capsule-driver-hda") | [yes](../../Cargo.toml#L1307 "nonos-capsule-driver-hda") | [README](../../userland/capsule_driver_hda/README.md) |
| `capsule_driver_ac97` | Audio: Intel AC97 | [`nonos-capsule-driver-ac97`](../../Cargo.toml#L350 "nonos-capsule-driver-ac97") | [yes](../../Cargo.toml#L1308 "nonos-capsule-driver-ac97") | [README](../../userland/capsule_driver_ac97/README.md) |
| `capsule_driver_usb_audio` | Audio: USB Audio playback | [`nonos-capsule-driver-usb-audio`](../../Cargo.toml#L327 "nonos-capsule-driver-usb-audio") | [yes](../../Cargo.toml#L1293 "nonos-capsule-driver-usb-audio") | [README](../../userland/capsule_driver_usb_audio/README.md) |
| `capsule_driver_usb_mic` | Audio: USB microphone | [`nonos-capsule-driver-usb-mic`](../../Cargo.toml#L331 "nonos-capsule-driver-usb-mic") | no | [README](../../userland/capsule_driver_usb_mic/README.md) |

Eleven of the 15 are in `microkernel-full-gui`. `capsule_driver_bootfb` has no feature and sets `CAPSULE_NOT_IN_IMAGE` ([`userland/capsule_driver_bootfb/Capsule.mk:34`](../../userland/capsule_driver_bootfb/Capsule.mk#L34 "CAPSULE_NOT_IN_IMAGE")). The Intel display engine, HID over SPI and the USB microphone build only through their own profiles ([`Cargo.toml:816`](../../Cargo.toml#L816 "microkernel-driver-intel-display"), [`Cargo.toml:938`](../../Cargo.toml#L938 "microkernel-driver-spi-hid"), [`Cargo.toml:900`](../../Cargo.toml#L900 "microkernel-driver-usb-mic")).

## Who may reach them

- Display: `DISPLAYS` lists the display endpoints in the order the compositor tries them, virtio-gpu first and the boot framebuffer last ([`src/services/registry/displays.rs:28`](../../src/services/registry/displays.rs#L28 "DISPLAYS")). `callers_of` answers `DISPLAY_CALLERS`, the compositor alone, for every name in it ([`src/services/registry/held_table.rs:70`](../../src/services/registry/held_table.rs#L70 "DISPLAY_CALLERS")).
- Input: PS/2, USB HID, I2C-HID, virtio-input, vmmouse and SPI-HID are held to `KERNEL_ONLY`, an empty list, because the kernel polls the keyboards and pointers itself ([`held_lists.rs:19`](../../src/services/registry/held_lists.rs#L19 "keyboards"), [`src/services/registry/held_table.rs:32-37`](../../src/services/registry/held_table.rs#L32-L37 "KERNEL_ONLY"), [`held_table.rs:46`](../../src/services/registry/held_table.rs#L46 "driver.spi_hid0")).
- Audio: HD Audio, AC97 and USB Audio answer `audio.server` only ([`src/services/registry/held_table.rs:49-51`](../../src/services/registry/held_table.rs#L49-L51 "audio.server")). The USB microphone is not held; it gates capture in the driver, and the host test lists it in `GATED_IN_USB` ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:30`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L30 "GATED_IN_USB")).

A Safe Mode boot starts none of the four audio drivers ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:24-31`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24-L31 "NOT_SAFE")). [Display](display.md), [Input drivers](input/README.md) and [Audio](audio.md) cover each driver.

## Limits

- No native AMD or NVIDIA display driver exists; such a machine draws through the firmware framebuffer ([Display](display.md)).
- The boot framebuffer driver is last in `DISPLAYS` as the fallback for any GPU, but no image carries it ([`displays.rs:36-38`](../../src/services/registry/displays.rs#L36-L38 "driver.bootfb0")). [Display](display.md) says how the desktop draws without a native driver.

## Check it yourself

```
grep -n 'driver\.' src/services/registry/displays.rs
grep -n 'KERNEL_ONLY\|audio.server' src/services/registry/held_table.rs
sed -n '/^microkernel-full-gui = \[/,/^\]/p' Cargo.toml | grep -E 'bga|svga|ac97|usb-audio|vmmouse|virtio-input|i2c-hid'
```
