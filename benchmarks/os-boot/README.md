# Boot to the City and memory at the desktop

The method and the clock for three rows of the 0.9.4 table: first boot to the
City in under 2 minutes (O-K1), every later boot in under 15 seconds (O-K2),
and boot time and resident memory at the desktop against Linux (O-K6)
([`os.md:11`](../../docs/release/0.9.4/os.md#L11 "O-K1")).

## How it works

`city_time.py` runs the boot command it is given, so its clock starts with
QEMU, and reads the serial log and the QMP socket of that command.

- Frames count only after the first display flush, the mark the selftest
  waits for ([`probe.py:32`](../../tools/nonos_selftest/probe.py#L32 "FLUSHED"),
  [`city_time.py:40`](city_time.py#L40 "FLUSHED")). The splash of the loader
  comes before it and is never timed as the City.
- After the mark, it takes a screendump every 0.5 s. A frame is dark when one
  colour covers 98 % of its samples, the rule of the BOOT row
  ([`frame.py:27`](../../tools/nonos_selftest/frame.py#L27 "UNIFORM"),
  [`city_time.py:63`](city_time.py#L63 "frame.dark")).
- It reports three times from launch: the first flush, the first frame that
  is not uniform (`city_lit_s`, the figure of the row), and the first lit
  frame equal to the one before it (`city_still_s`, the desktop settled)
  ([`city_time.py:69`](city_time.py#L69 "digest == self.last")).
- After the first lit frame it watches 30 s more for stillness, then stops.
  A dark frame between two lit ones starts the stillness test again. A boot
  that never shows a lit frame before the deadline is reported `not reached`
  and exits 1.
- It reads the serial log from where it ends at launch, so an older log at the
  same path is never read as this boot
  ([`city_time.py:93`](city_time.py#L93 "getsize")).

`--mark` replaces the flush mark with a pattern of another kernel: a Linux
guest whose desktop session writes one line to its serial port at start is
timed by the same clock.

## Method

- The figure of each boot row is QEMU start to the first non-uniform
  screendump after the first flush, `city_lit_s`; `city_still_s` is
  published beside it.
- O-K1: `city_time.py` around the first boot of a freshly written image or
  installed disk, under KVM on the runner; `city_lit_s` below 120 s passes.
  The HP laptop has no QMP: the owner times it from power on to the settled
  desktop, by video at 30 frames per second or more.
- O-K2: 10 later boots of the same disk; every `city_lit_s` below 15 s
  passes, and the median and maximum are published.
- O-K6, time: the O-K2 runs, against a Linux guest of the same vCPU count and
  memory, timed with `--mark city-session-up`, the line
  `linux_desktop_mark.sh` writes to serial when the desktop session starts
  ([`linux_desktop_mark.sh:26`](linux_desktop_mark.sh#L26 "city-session-up"));
  both kernel versions and the Linux desktop are recorded.
- O-K6, memory: 60 s after `city_lit_s`, NONOS in use, which is total less
  free ([`mem.rs:46`](../../userland/capsule_terminal/src/rail/mem.rs#L46 "summarize")),
  against Linux `MemTotal` less `MemFree` from `/proc/meminfo` on the same
  idle desktop, both in KiB; the same script writes it to serial 60 s after
  its mark ([`linux_desktop_mark.sh:29`](linux_desktop_mark.sh#L29 "city-mem-in-use-kib")).
- Each run keeps: the commit, the image sha256, the command, the JSON line of
  the clock, the serial log and the last capture.
- `reduce_boot.py` turns the runs of both kernels into the published table:
  the median and maximum `city_lit_s` per kernel, every boot that never lit
  named, and the O-K2 verdict, every boot under 15 s
  ([`reduce_boot.py:75`](reduce_boot.py#L75 "ok2")).

## Where the boot time goes

`boot_steps.py` runs `city_time.py` around the same boot command several
times, 5 by default, and reads the kernel's boot marks from the part of the
serial log each boot wrote: `[BENCH] <uptime ms> <event>`, which
`sys::bench::mark` prints at each stage of the kernel's bring-up. A step is
the time between two consecutive marks, and a mark printed again later keeps
its first place
([`boot_steps.py:47`](boot_steps.py#L47 "steps")). It prints each step's
median, slowest first, and
`BOOT: median <s> s over <n> runs; slowest step <from> -> <to> <ms> ms`; a
run that never lit fails it, as in `reduce_boot.py`. The figure is
`city_lit_s`, so a cut is held to the same clock as the O-K2 row: the
before and after figures come from one script on one machine.

## Limits

- Lit and still say the screen shows something and stopped changing; they do
  not say it is the City. The kept capture is the check, and a row passes
  only with the 1080p and 4K screenshots the release rule asks for.
- A desktop that animates without pause never holds still: its
  `city_still_s` is empty, never timed short.
- Poll steps of 0.5 s bound the resolution; a screendump of QEMU costs time
  in the host, not in the guest.

## Check it yourself

```sh
python3 benchmarks/os-boot/city_time.py --serial target/qemu/serial.log \
    --shot <out>/city.ppm -- <the boot command of the row>
python3 benchmarks/os-boot/test_city_time.py
python3 benchmarks/os-boot/reduce_boot.py <nonos-runs> <linux-runs> --nonos-mem-kib <in use>
python3 benchmarks/os-boot/test_reduce_boot.py
python3 benchmarks/os-boot/boot_steps.py --serial target/qemu/serial.log \
    --shot <out>/city.ppm --runs 5 -- <the boot command of the row>
python3 benchmarks/os-boot/test_boot_steps.py
```

The boot command must start QEMU with QMP on `target/qemu/qmp.sock`, as
`tools/nonos_qemu` does, or pass that socket with `--qmp`.
