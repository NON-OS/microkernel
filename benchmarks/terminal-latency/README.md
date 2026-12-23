# Terminal input latency

The input latency part of the CMP-TRM row of the 0.9.4 release table: the
time from a key pressed to the frame that shows it, timed from the host on
a booted machine under QEMU, so the NONOS terminal and other terminals can
be timed by one harness on one machine.

## How it works

`run.py` boots an image the way `tools/nonos-drive` does
([`tools/nonos_drive/machine.py:32`](../../tools/nonos_drive/machine.py#L32 "start")),
takes the steps of a steps file that bring a terminal to the front with its
cursor in a given box, then times
([`benchmarks/terminal-latency/run.py:50`](run.py#L50 "main")).
It speaks QMP through the client the install runs use
([`userland/capsule_install/e2e/qmp.py:44`](../../userland/capsule_install/e2e/qmp.py#L44 "Qmp"))
and reads frames with the selftest reader
([`tools/nonos_selftest/frame.py:81`](../../tools/nonos_selftest/frame.py#L81 "read")).

One key
([`benchmarks/terminal-latency/probe.py:79`](probe.py#L79 "one")):
the box is read, the key is sent with QMP `send-key`, and the box is read
again by QMP `screendump`, dump after dump, until it differs. The time
from the key to the end of that dump is the figure. Keys alternate a
letter and backspace, so the cursor stays put and each key changes the
box. A key whose box has not changed after 2 s counts as missed, never
as fast.

A run
([`benchmarks/terminal-latency/probe.py:99`](probe.py#L99 "measure")):
20 untimed keys, then 200 timed, 100 ms apart. The line gives the p50 and
p90 in ms by the index rule of the kernel latency figures, the keys missed,
the resolution and the noise:

- **resolution**: the median time one dump took. A change shows at the end
  of the first dump that has it, so no figure finer than this is claimed.
- **noise**: before any key, 20 dumps 100 ms apart with no input; how many
  differ from the first
  ([`benchmarks/terminal-latency/probe.py:69`](probe.py#L69 "noise")).
  A box that changes alone, such as a blinking cursor, would be timed as a
  draw, so a run with noise above 0 needs a box away from the blink.

The tests run the probe against a fake QMP that draws the box a set
number of dumps after each key, or never, or on every dump
([`benchmarks/terminal-latency/test_probe.py:41`](test_probe.py#L41 "FakeQmp")).

## Limits

- The figure includes the terminal, the display path of QEMU and the cost
  of a dump. It ranks terminals booted under the same QEMU on
  the same machine; it is not the latency a person sees on a panel. That
  figure needs a camera or a photodiode on real hardware.
- The steps file and the box depend on the image: where the terminal opens
  and where its cursor sits. They are inputs of the run, given with the
  result.
- Other terminals (foot, xterm) are timed by the same harness in a Linux
  guest booted the same way; that guest is a later unit.

## Check it yourself

Each rule of the probe (`mutants.json`) is broken in turn in a copy of the
directory, and the tests must fail every time; `test_mutants.py` runs them.

```sh
python3 -m unittest discover -s benchmarks/terminal-latency -p 'test_*.py'
python3 benchmarks/terminal-latency/run.py --image IMG --steps FILE --box X,Y,W,H
cat target/terminal-latency/latency.log
```
