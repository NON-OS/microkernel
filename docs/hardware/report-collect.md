# Reporting a machine: the log and the device list

What a useful report holds, and how to read the log and the device list in the NONOS Terminal.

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
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

## Where this comes from

The source behind the facts above, at the commit in the footer.

- Read the log in the NONOS Terminal
  - The first 64 KiB kept, then the latest 64 KiB: `CAPACITY` in [`src/sys/serial/tail.rs:27-32`](../../src/sys/serial/tail.rs#L27-L32 "CAPACITY").
  - `log` reads it back: `run` in [`userland/capsule_terminal/src/command/builtin/log.rs:32-54`](../../userland/capsule_terminal/src/command/builtin/log.rs#L32-L54 "run").
  - The newest 200 lines: `NEWEST` in [`userland/capsule_terminal/src/command/builtin/log_lines.rs:27`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27 "NEWEST").
  - Lines that name any word, ignoring case: `contains` in [`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-29`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L29 "NEWEST").
  - `push` sends an HTTP PUT, on Direct only: `run` in [`userland/capsule_terminal/src/command/builtin/nox/push/run.rs:31-46`](../../userland/capsule_terminal/src/command/builtin/nox/push/run.rs#L31-L46 "run").
  - Hardened and Air-Gapped images keep nothing: `keep` in `src/sys/serial/tail.rs:49-54`.
  - The on-screen boot log is off unless built in: `FBCONSOLE` in [`src/sys/boot_log/init.rs:31-36`](../../src/sys/boot_log/init.rs#L31-L36 "FBCONSOLE").
