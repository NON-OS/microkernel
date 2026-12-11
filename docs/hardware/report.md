# Reporting a machine

Tell the NONOS team what NONOS 0.9.2 did on your machine, so it can enter the [support matrix](MATRIX.md) or get a driver fixed.

## What a useful report holds

- Which image you ran: the file name and where it came from, or, if you built it, the commit and the [build profile](../overview/glossary-boot-root-record.md#build-profile) (Standard, Hardened, Air-Gapped, QEMU).
- The CPU family and the memory size, for example Intel Gemini Lake, 8 GB.
- The ids of the chips that matter: PCI vendor:device for controllers, USB vendor:product for adapters.
- The NONOS log lines for those devices.
- What you did, what you expected and what happened, and whether it happens on every boot.

A device that works is worth reporting too. The matrix lists real hardware only from reports.

## Read the log in the NONOS Terminal

You do not need a serial port. The kernel keeps what it writes to its [serial console](../overview/glossary-rollback-index.md#serial-console) in memory: the first 64 KiB of the boot for good, then the latest 64 KiB. The Terminal `log` command reads it back.

```mermaid
flowchart LR
    Kernel[kernel lines] --> Serial[serial console]
    Drivers[drivers with the Debug capability] --> Serial
    Serial --> Port[serial port, when the machine has one]
    Serial --> Copy[in-memory copy, on images with capsule-serial-debug]
    Copy --> Log[the Terminal log command]
```

Open the Terminal and type:

```text
log
log driver- exit
log touchpad i2chid
log hda audio
log rtl8821ce nvme
log warn error
```

Not tested in this release.

`log` alone shows the newest 200 lines. With words, it shows every line that names any of them, ignoring case. Like any command, its output can go to a file, as in `log hda > hda-log.txt`. That file lives in the [file store](../overview/glossary-dma-pool.md#file-store), in memory, and NONOS 0.9.2 cannot copy it to a USB stick. To take it off the machine, `push hda-log.txt host:port/path` sends it as an HTTP PUT to a server on your network that accepts uploads, and only when the default network is Direct. Otherwise copy the lines you need by hand.

The log is there on Standard, QEMU and [development images](../overview/glossary-claim-epoch.md#development-image): Standard keeps the console lines of the kernel through `nonos-log-tail`, and QEMU and development images keep the capsules' lines too through `capsule-serial-debug` (`tools/nix/config.nix`, `src/sys/serial/tail.rs`). A Hardened or Air-Gapped image keeps nothing, and `log` answers `log: no line matches`. On such an image the kernel lines still reach a serial port, if the machine has one. They do not reach the screen: the kernel on-screen boot log is off unless the kernel is built with `NONOS_FBCONSOLE=1`, which no build profile sets (see [Logging](../kernel/logging.md)). Without a serial port, describe what the screen and Settings showed instead.

## The device list

Every boot writes one `[HW]` line for each device the kernel found, before it starts any driver, and a count after them (`src/hardware/inventory/report.rs`, `say`). `log HW > devices.txt` in the Terminal keeps them. A PCI function is named by its vendor:device ids and its class, an ACPI device by its PNP id, then comes one of four verdicts:

```text
[HW] 8086:125c 02/00 driven by driver_igc
[HW] 10ec:c852 02/80 known, held: no driver for this Realtek Wi-Fi part (RTL8852AE, RTL8852CE and kin)
[HW] 8086:29c0 06/00 needs no driver
[HW] acpi PNP0303 driven by driver_ps2_input
[HW] 14c3:0616 02/80 unknown
[HW] 31 driven, 2 known and held, 9 need none, 1 unknown
```

- `driven by` names the driver capsule that takes the part. The lines of the driver say whether it came up; a driver this image does not carry also shows here, and its spawn line then says so.
- `known, held` is a part NONOS recognises and has no driver for, with the reason.
- `needs no driver` is a bridge or platform function the firmware has already set up.
- `unknown` is a part no table names. Those lines are the ones worth sending: each is a driver to write.

The lines hold no serial number, MAC address or other value that names one machine (`report_text.rs`, the proofs in `userland/kernel_proofs/src/inventory_ids/report_tests.rs`), so the file can be sent as written. USB devices are not in it: the USB host drivers find them after the list is written. Added on 27 October 2026; seen on QEMU under KVM (in the serial log of the run that `docs/release-evidence/0.9.3/wallet-no-tpm-kvm/README.md` records; the log is not in the tree), not yet on a real machine.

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

## What not to include

- No Wi-Fi network names, passwords or keys. Remove any `log` line that shows one.
- No serial numbers. Leave out `lsusb -v` and any disk or device serial.
- No MAC addresses or IP addresses.
- No user names, file names or contents from your own files.
- No brand or model. The Machine field of the form asks for a vendor and model, but NONOS lists machines by CPU family and chips only: put the CPU family and memory size there, and the ids under Device involved.

## Where to send it

Open an issue on GitHub at [NON-OS/microkernel](https://github.com/NON-OS/microkernel/issues/new/choose) and choose the form "Hardware or boot bug". Its fields map to what you collected:

| Form field | What to put there |
|---|---|
| Machine | CPU family and memory size, or the QEMU command line for a virtual machine |
| Architecture | x86_64, aarch64 or riscv64 |
| Build | the image file and where it came from, or the commit and profile |
| Serial log | the `log` lines, trimmed in the middle if long, keeping the start and the failure; with no log, what the screen showed |
| What you expected, and what happened instead | in your own words |
| Device involved | the PCI or USB id |

A security problem does not go in a public issue. See [Reporting a vulnerability](../security/reporting-a-vulnerability.md).

## Where this comes from

The source behind the facts above, at the commit in the footer.

- Read the log in the NONOS Terminal
  - The first 64 KiB kept, then the latest 64 KiB: `CAPACITY` in [`src/sys/serial/tail.rs:27-32`](../../src/sys/serial/tail.rs#L27-L32 "CAPACITY").
  - `log` reads it back: `run` in [`userland/capsule_terminal/src/command/builtin/log.rs:32-54`](../../userland/capsule_terminal/src/command/builtin/log.rs#L32-L54 "run").
  - The newest 200 lines: `NEWEST` in [`userland/capsule_terminal/src/command/builtin/log.rs:30`](../../userland/capsule_terminal/src/command/builtin/log.rs#L30 "NEWEST").
  - Lines that name any word, ignoring case: `contains` in [`userland/capsule_terminal/src/command/builtin/log.rs:58-60`](../../userland/capsule_terminal/src/command/builtin/log.rs#L58-L60 "contains").
  - `push` sends an HTTP PUT, on Direct only: `run` in [`userland/capsule_terminal/src/command/builtin/nox/push/run.rs:31-46`](../../userland/capsule_terminal/src/command/builtin/nox/push/run.rs#L31-L46 "run").
  - Hardened and Air-Gapped images keep nothing: `keep` in `src/sys/serial/tail.rs:49-54`.
  - The on-screen boot log is off unless built in: `FBCONSOLE` in [`src/sys/boot_log/init.rs:31-36`](../../src/sys/boot_log/init.rs#L31-L36 "FBCONSOLE").
- What the lines mean
  - The `[DRIVER-...]` lines: `present` in [`src/userspace/init/spawn_plan/device_present.rs:50-56`](../../src/userspace/init/spawn_plan/device_present.rs#L50-L56 "present").
  - The `[EXIT]` line: `words` in [`src/process/exit/end_rule.rs:40-46`](../../src/process/exit/end_rule.rs#L40-L46 "words"). No line after a signal: `told` in `src/process/exit/end_rule.rs:31-35`.
  - The Debug capability, for the sound driver: `serial_debug_cap` in [`src/hardware/hda_capsule/spawn.rs:62`](../../src/hardware/hda_capsule/spawn.rs#L62 "serial_debug_cap").
  - Started without it, for the PS/2 driver: `requested_caps` in [`src/hardware/ps2_kbd_capsule/spawn.rs:55-61`](../../src/hardware/ps2_kbd_capsule/spawn.rs#L55-L61 "requested_caps").
  - The `version` command: `run` in [`userland/capsule_terminal/src/command/builtin/version.rs:30-40`](../../userland/capsule_terminal/src/command/builtin/version.rs#L30-L40 "run").
  - The `capsules` command: `run` in [`userland/capsule_terminal/src/command/builtin/capsules.rs:33`](../../userland/capsule_terminal/src/command/builtin/capsules.rs#L33 "run").
  - The `display` command: `run` in [`userland/capsule_terminal/src/command/builtin/display.rs:25-39`](../../userland/capsule_terminal/src/command/builtin/display.rs#L25-L39 "display").
- Where to send it
  - The `name` of the form, Hardware or boot bug: `.github/ISSUE_TEMPLATE/hardware-bug.yml:1`.

## See also

- [Support matrix](MATRIX.md)
- [Troubleshooting](../install/troubleshooting.md)
- [Terminal](../using/terminal.md)
- [Logging](../kernel/logging.md)
- [Drivers](../drivers/README.md)
- [Reporting a vulnerability](../security/reporting-a-vulnerability.md)
