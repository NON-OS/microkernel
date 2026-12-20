# Real-hardware checklist: power, clock and threads

The battery, AC and lid checks on the reference laptop, the clock page, and the thread and revoke checks.

## Battery, AC and lid: reference laptop (Gemini Lake)

capsule_acpi runs the AML of the laptop and reads the battery through the
embedded controller; it is built power-only (`userland/capsule_acpi/README.md`,
"Release build"), so it changes nothing else on the machine. It has never
run on this laptop: QEMU has no battery. The `[ACPI]` lines of the capsule
print on a development image only (`standard-dev`, `Debug` granted to the
capsule); on Standard, the bar and About are the test.

- [ ] What to boot: `standard-dev` from the same commit as the result you
      report, on battery, AC unplugged, lid open.
- [ ] The bar, within a minute of the desktop: a percentage beside a gauge
      ("57%"), not "Battery status unavailable" and not "No battery". Note
      the percentage, and what the setup screen of the firmware or another
      OS says it is (a few points apart is fine).
- [ ] About, System: the Power card says Battery `57%` (the same number),
      State `Discharging`, AC `Offline`.
- [ ] Plug the AC in. Within a minute the bar says "57% Charging" and
      About says State `Charging`, AC `Online`. A full battery on AC says
      the number alone and State `Not charging`. Unplug: within a minute
      the word Charging goes and About says `Discharging`, `Offline`.
      Note how many seconds each change took: under a few is the EC
      event; up to a minute is the poll.
- [ ] Close the lid for five seconds, then open it: the screen goes dark
      while it is closed and lights again (within 2 s of opening). The
      machine stays on.
- [ ] Press the power button once, briefly: the desktop power choice
      appears, as it did before this capsule. Nothing powers off by itself.
- [ ] In the Terminal: `log acpi > acpi.txt`. It should hold, in order:
      `[ACPI] build: power only`, `[ACPI] EC data=...`
      (ports and GPE), the `_REG failed in 0 scopes` and `_INI` lines, `inventory: N devices`,
      `GPEs armed ...`, `[ACPI] sci irq=...`, `first publish pass done`,
      and `power battery=yes charge=57 ac=offline` (again on each change),
      plus the kernel `[ACPI] region ...` grants and its posture line.
      Then `log driver- exit > drivers.txt` as usual.
- [ ] Send back: `acpi.txt`, `drivers.txt`, photos of the bar on battery
      and on AC, and the About Power card. Say if any line reads `faulted`,
      `refused`, `SCI not bound` or `no usable`, and quote it. The lines
      carry no serial number: the serial string of the battery is never logged.

## The clock page

Capsules read the monotonic clock from a read-only page the kernel maps
into each of them (`src/sys/clock/page/`), not by syscall. Any image from
the same commit.

- [ ] In the Terminal: `log CLOCK`. One line, early in the boot:
      `[CLOCK] page at 0x7fff00000000 hz=<rate> user-counter=yes`, with the
      rate within a percent of the base clock of the CPU. `user-counter=no`, or
      `no clock page`, means every capsule reads the clock by syscall: say so.
- [ ] The clock of the bar advances one minute per minute against a phone for
      ten minutes, and the animation of an app (the seconds of the clock app) does not
      stall or jump.
- [ ] `log CAP-DENY` holds no `MkClockPage` line and `log MUNMAP` no refusal
      at `0x7fff00000000`.
- [ ] Send back: the `[CLOCK]` line and the CPU model.

## Threads, revoke and the syscall kill

Paths only a boot exercises since the capability changes of 2026-11-02.
Any image from the same commit.

- [ ] Thread spawn: open the browser (its workers are threads) and load a
      page. It works as before; `log CAP-DENY` holds no line for its pid.
- [ ] A thread leaving while its sibling runs: close the browser tab, then
      the browser. Where the first thread to leave held the address space,
      `log CAPS` shows `[CAPS] pid=<n> holds asid <a> after pid=<m> left`.
      `holds asid ... unbound` is a failure: send it.
- [ ] A revoke reaching every thread: no shipped program calls
      `MkCapRevoke` yet, so a boot cannot drive one; the host model
      (kernel_proofs `gate_race_tests`) is its proof until one does. If a
      `[CAPS] pid=<n> revoked <mask>: <k> thread(s) reissued` line appears
      anyway, send it with what was running.
- [ ] No capsule is killed for a call outside its manifest in normal use:
      after the session above, `log CAP-KILL` is empty. Any line names the
      capsule and the call: send it.
- [ ] Send back: the `CAPS` and `CAP-KILL` lines.
