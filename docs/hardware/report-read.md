# Reporting a machine: reading the lines and the ids

What each log line means, and how to read the device ids from another operating system.

## What the lines mean

| Search word | Example line | Written by |
|---|---|---|
| `driver-` | `[DRIVER-HDA] capsule spawned`, `[DRIVER-NVME] no controller present, not spawned` | the kernel, for each driver it starts or skips at boot |
| `exit` | `[EXIT] driver.<name> status 2: no device present, not started`, or status 6: `device present, bring-up failed and was given up` | the kernel, when a driver ends |
| `touchpad` | `[INFO] touchpad <id> on I2C bus <bus> addr <address> <speed> kHz, ...` | the kernel, from the ACPI tables |
| `acpi` | `[ACPI] power button: fixed feature, polled; a press goes to the desktop as the Power key` | the kernel |
| `hda`, `audio` | `[HDA] controller 8086:<id>`, `[HDA] no playable output: <reason>` | the sound driver and server |
| `i2chid` | `[i2chid] bind addr=<address> ...` | the touchpad driver |
| `rtl8821ce`, `nvme` | the Wi-Fi and NVMe drivers' own lines | those drivers |

The kernel writes the `[DRIVER-...]` lines when it starts a driver or decides not to, and the `[EXIT]` line when a driver ends with any status other than 0, in words for status 2 and 6 and as `ended with an error` for the rest. A driver ended by a signal gets no `[EXIT]` line; a fault has the line of the trap handler already.

A driver writes lines of its own only when the kernel grants it the Debug [capability](../overview/glossary-boot-root-record.md#capability). The sound, NVMe, RTL8821CE Wi-Fi and I2C-HID touchpad drivers get it, and so do the virtio disk, network and display drivers. The I2C controller, xHCI, USB HID, AHCI, Intel Wi-Fi, e1000 and RTL8169 drivers declare it optional since this release, so they get it on the same images and nowhere else (`serial_debug_cap`). The PS/2 and USB storage drivers are still started without it; for those the kernel `[DRIVER-...]` and `[EXIT]` lines are all the log has.

Three more Terminal commands help:

```text
version
capsules
display
```

Not tested in this release.

`version` names the release and who signed the Terminal. `capsules` lists every [capsule](../overview/glossary-boot-root-record.md#capsule) running, with the capabilities the kernel granted it, so you can see which drivers are up. `display` prints the screen size.

## Read the ids on another operating system

Boot a Linux live system on the same machine and run:

```text
lspci -nn
lsusb
```

Not tested in this release.

`lspci -nn` prints each PCI function with its class code and its vendor:device pair in brackets. `lsusb` prints `ID` and the vendor:product pair for each USB device. The class code tells you which NONOS driver to look at; most drivers then match by vendor and device id, as the [support matrix](MATRIX.md) lists. A controller the firmware declares only in ACPI, such as an AMD I2C controller, does not appear in `lspci` at all.

| Class code | What it is | NONOS driver |
|---|---|---|
| 0403, 0401 | HD Audio controller | `capsule_driver_hda` |
| 0280 | Wi-Fi | `capsule_driver_rtl8821ce`, `capsule_driver_iwlwifi` |
| 0200 | Ethernet | the Ethernet drivers, matched by id |
| 0108 | NVMe | `capsule_driver_nvme` |
| 0106, 0104 | SATA, RAID | `capsule_driver_ahci` |
| 0805 | SD host; on the Intel ids the driver lists, the internal eMMC | `capsule_driver_ahci` |
| 0c03 | USB host | `capsule_driver_xhci`, for xHCI |
| 0c80, 1180 | Intel LPSS, where the I2C touchpad controller sits | `capsule_driver_i2c_pci` |
| 03xx | display | none on real hardware: the desktop uses the firmware framebuffer; `capsule_driver_virtio_gpu` in a virtual machine |

The [support matrix](MATRIX.md) lists each driver ids. If a device you care about is not there, report it anyway: that is how a driver gets written.

## Where this comes from

The source behind the facts above, at the commit in the footer.

- What the lines mean
  - The `[DRIVER-...]` lines: `present` in [`src/userspace/init/spawn_plan/device_present.rs:50-56`](../../src/userspace/init/spawn_plan/device_present.rs#L50-L56 "present").
  - The `[EXIT]` line: `words` in [`src/process/exit/end_rule.rs:40-46`](../../src/process/exit/end_rule.rs#L40-L46 "words"). No line after a signal: `told` in `src/process/exit/end_rule.rs:31-35`.
  - The Debug capability, for the sound driver: `serial_debug_cap` in [`src/hardware/hda_capsule/spawn.rs:62`](../../src/hardware/hda_capsule/spawn.rs#L62 "serial_debug_cap").
  - Started without it, for the PS/2 driver: `requested_caps` in [`src/hardware/ps2_kbd_capsule/spawn.rs:55-61`](../../src/hardware/ps2_kbd_capsule/spawn.rs#L55-L61 "requested_caps").
  - The `version` command: `run` in [`userland/capsule_terminal/src/command/builtin/version.rs:30-40`](../../userland/capsule_terminal/src/command/builtin/version.rs#L30-L40 "run").
  - The `capsules` command: `run` in [`userland/capsule_terminal/src/command/builtin/capsules.rs:33`](../../userland/capsule_terminal/src/command/builtin/capsules.rs#L33 "run").
  - The `display` command: `run` in [`userland/capsule_terminal/src/command/builtin/display.rs:25-39`](../../userland/capsule_terminal/src/command/builtin/display.rs#L25-L39 "display").
