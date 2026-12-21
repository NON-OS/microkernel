# Reporting a machine: what to leave out and where to send it

What a report must not hold, and where it goes.

## What not to include

- No Wi-Fi network names, passwords or keys. Remove any `log` line that shows one.
- No serial numbers. Leave out `lsusb -v` and any disk or device serial.
- No MAC addresses or IP addresses.
- No user names, file names or contents from your own files.
- No brand or model. The Machine field of the form asks for a vendor and model, but NONOS lists machines by CPU family and chips only: put the CPU family and memory size there, and the ids under Device involved.

## Where to send it

Open an issue on GitHub at [NON-OS/microkernel](https://github.com/NON-OS/microkernel/issues/new/choose) and choose the form "Hardware or boot bug" ([`hardware-bug.yml:1`](../../.github/ISSUE_TEMPLATE/hardware-bug.yml#L1 "name")). Its fields map to what you collected ([`hardware-bug.yml:13-50`](../../.github/ISSUE_TEMPLATE/hardware-bug.yml#L13-L50 "label")):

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

- Where to send it
  - The `name` of the form, Hardware or boot bug: [`.github/ISSUE_TEMPLATE/hardware-bug.yml:1`](../../.github/ISSUE_TEMPLATE/hardware-bug.yml#L1 "name").
