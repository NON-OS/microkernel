# Driver capsules: display, input and audio

The 16 driver capsules for what a person sees, touches and hears: display adapters, keyboards and pointers, and sound. The kernel holds each display driver to the compositor, each input driver to no capsule at all, and each playback driver to the audio server, so no app reaches the screen, the keys or the speakers past the services that own them ([`src/services/registry/held.rs:53-58`](../../src/services/registry/held.rs#L53-L58 "callers_of")). Part of [Driver capsules and images](driver-capsules.md).

## The drivers

| Capsule | Device class | Feature | In `microkernel-full-gui` | README |
|---|---|---|---|---|
| `capsule_driver_virtio_gpu` | Display: virtio GPU | [`Cargo.toml:306`](../../Cargo.toml#L306 "nonos-capsule-driver-virtio-gpu") | [`Cargo.toml:306`](../../Cargo.toml#L306 "nonos-capsule-driver-virtio-gpu") | [README](../../userland/capsule_driver_virtio_gpu/README.md) |
| `capsule_driver_vmware_svga` | Display: VMware SVGA II | [`Cargo.toml:331`](../../Cargo.toml#L331 "nonos-capsule-driver-vmware-svga") | [`Cargo.toml:331`](../../Cargo.toml#L331 "nonos-capsule-driver-vmware-svga") | [README](../../userland/capsule_driver_vmware_svga/README.md) |
| `capsule_driver_bga` | Display: Bochs adapter | [`Cargo.toml:335`](../../Cargo.toml#L335 "nonos-capsule-driver-bga") | [`Cargo.toml:335`](../../Cargo.toml#L335 "nonos-capsule-driver-bga") | [README](../../userland/capsule_driver_bga/README.md) |
| `capsule_driver_intel_display` | Display: Intel display engine | [`Cargo.toml:336`](../../Cargo.toml#L336 "nonos-capsule-driver-intel-display") | no | [README](../../userland/capsule_driver_intel_display/README.md) |
| `capsule_driver_bootfb` | Display: boot framebuffer | none ([`userland/capsule_driver_bootfb/Capsule.mk:36`](../../userland/capsule_driver_bootfb/Capsule.mk#L36 "CAPSULE_NOT_IN_IMAGE")) | no | [README](../../userland/capsule_driver_bootfb/README.md) |
| `capsule_driver_ps2_input` | Input: i8042 keyboard, mouse | [`Cargo.toml:308`](../../Cargo.toml#L308 "nonos-capsule-driver-ps2-input") | [`Cargo.toml:308`](../../Cargo.toml#L308 "nonos-capsule-driver-ps2-input") | [README](../../userland/capsule_driver_ps2_input/README.md) |
| `capsule_driver_usb_hid` | Input: USB HID | [`Cargo.toml:311`](../../Cargo.toml#L311 "nonos-capsule-driver-usb-hid") | [`Cargo.toml:311`](../../Cargo.toml#L311 "nonos-capsule-driver-usb-hid") | [README](../../userland/capsule_driver_usb_hid/README.md) |
| `capsule_driver_i2c_hid` | Input: HID over I2C | [`Cargo.toml:320`](../../Cargo.toml#L320 "nonos-capsule-driver-i2c-hid") | [`Cargo.toml:320`](../../Cargo.toml#L320 "nonos-capsule-driver-i2c-hid") | [README](../../userland/capsule_driver_i2c_hid/README.md) |
| `capsule_driver_spi_hid` | Input: HID over SPI | [`Cargo.toml:345`](../../Cargo.toml#L345 "nonos-capsule-driver-spi-hid") | no | [README](../../userland/capsule_driver_spi_hid/README.md) |
| `capsule_driver_apple_hid` | Input: keyboard and trackpad of an Apple silicon Mac | [`Cargo.toml:347`](../../Cargo.toml#L347 "nonos-capsule-driver-apple-hid") | no | [README](../../userland/capsule_driver_apple_hid/README.md) |
| `capsule_driver_virtio_input` | Input: virtio | [`Cargo.toml:309`](../../Cargo.toml#L309 "nonos-capsule-driver-virtio-input") | [`Cargo.toml:309`](../../Cargo.toml#L309 "nonos-capsule-driver-virtio-input") | [README](../../userland/capsule_driver_virtio_input/README.md) |
| `capsule_driver_vmmouse` | Input: VMware absolute pointer | [`Cargo.toml:364`](../../Cargo.toml#L364 "nonos-capsule-driver-vmmouse") | [`Cargo.toml:364`](../../Cargo.toml#L364 "nonos-capsule-driver-vmmouse") | [README](../../userland/capsule_driver_vmmouse/README.md) |
| `capsule_driver_hda` | Audio: Intel HD Audio | [`Cargo.toml:361`](../../Cargo.toml#L361 "nonos-capsule-driver-hda") | [`Cargo.toml:361`](../../Cargo.toml#L361 "nonos-capsule-driver-hda") | [README](../../userland/capsule_driver_hda/README.md) |
| `capsule_driver_ac97` | Audio: Intel AC97 | [`Cargo.toml:362`](../../Cargo.toml#L362 "nonos-capsule-driver-ac97") | [`Cargo.toml:362`](../../Cargo.toml#L362 "nonos-capsule-driver-ac97") | [README](../../userland/capsule_driver_ac97/README.md) |
| `capsule_driver_usb_audio` | Audio: USB Audio playback | [`Cargo.toml:337`](../../Cargo.toml#L337 "nonos-capsule-driver-usb-audio") | [`Cargo.toml:337`](../../Cargo.toml#L337 "nonos-capsule-driver-usb-audio") | [README](../../userland/capsule_driver_usb_audio/README.md) |
| `capsule_driver_usb_mic` | Audio: USB microphone | [`Cargo.toml:341`](../../Cargo.toml#L341 "nonos-capsule-driver-usb-mic") | no | [README](../../userland/capsule_driver_usb_mic/README.md) |

Eleven of the 16 are in `microkernel-full-gui`. `capsule_driver_bootfb` has no feature and sets `CAPSULE_NOT_IN_IMAGE` ([`userland/capsule_driver_bootfb/Capsule.mk:36`](../../userland/capsule_driver_bootfb/Capsule.mk#L36 "CAPSULE_NOT_IN_IMAGE")). The Intel display engine, HID over SPI and the USB microphone build only through their own profiles ([`Cargo.toml:841`](../../Cargo.toml#L841 "microkernel-driver-intel-display"), [`Cargo.toml:963`](../../Cargo.toml#L963 "microkernel-driver-spi-hid"), [`Cargo.toml:925`](../../Cargo.toml#L925 "microkernel-driver-usb-mic")).

## Who may reach them

- Display: `DISPLAYS` lists the display endpoints in the order the compositor tries them, virtio-gpu first and the boot framebuffer last ([`src/services/registry/displays.rs:28`](../../src/services/registry/displays.rs#L28 "DISPLAYS")). `callers_of` answers `DISPLAY_CALLERS`, the compositor alone, for every name in it ([`src/services/registry/held_table.rs:80`](../../src/services/registry/held_table.rs#L80 "DISPLAY_CALLERS")).
- Input: PS/2, USB HID, virtio-input, vmmouse, SPI-HID and the Apple keyboard are held to `KERNEL_ONLY`, an empty list, because the kernel polls the keyboards and pointers itself ([`held_lists.rs:19`](../../src/services/registry/held_lists.rs#L19 "keyboards"), [`src/services/registry/held_table.rs:32-37`](../../src/services/registry/held_table.rs#L32-L37 "KERNEL_ONLY"), [`src/services/registry/held_table.rs:50`](../../src/services/registry/held_table.rs#L50 "driver.spi_hid0")). The I2C-HID drivers answer setup alone, which asks whether a keyboard is there and is told nothing more ([`src/services/registry/held_table.rs:36-37`](../../src/services/registry/held_table.rs#L36-L37 "driver.i2c_hid0")).
- Audio: HD Audio, AC97 and USB Audio answer `audio.server` only ([`src/services/registry/held_table.rs:53-55`](../../src/services/registry/held_table.rs#L53-L55 "audio.server")). The USB microphone is not held; it gates capture in the driver, and the host test lists it in `GATED_IN_USB` ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:30`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L30 "GATED_IN_USB")).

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
