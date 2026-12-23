# Soak

The harness of the SOAK row of the 0.9.4 release table: a booted image
under a repeated load for a set number of hours, 24 for the row, and a
verdict of whether it ran the whole time without a crash.

## How it works

`run.py` boots an image the way `tools/nonos-drive` does and repeats a
steps file, one cycle of the load, until the hours are up
([`benchmarks/soak/run.py:50`](run.py#L50 "main")). The load is a
nonos-drive steps file, so a cycle is what a person does at the machine:
keys, typing, waits for serial text.

The loop
([`benchmarks/soak/loop.py:27`](loop.py#L27 "soak"))
fails the run on the first of:

- a step of a cycle that does not happen, such as serial text a program
  no longer prints: a hang or a dead service prints no crash line, so
  this is how either is caught;
- a crash line in the serial log since the last cycle
  ([`benchmarks/soak/judge.py:25`](judge.py#L25 "CRASH")): a panic of
  any kind (`[PANIC`), a fatal stop (`[FATAL]`), a fault taken while
  reporting one, or a line given with `--fail-text` that the image prints
  when one of its programs dies
  ([`benchmarks/soak/judge.py:28`](judge.py#L28 "crashes"));
- QEMU reporting the guest as anything but running.

The log is read up to its last whole line, and a line still being written
is read on the next cycle, so a crash line is never split across two reads
([`benchmarks/soak/loop.py:42`](loop.py#L42 "whole lines"),
[`benchmarks/soak/test_soak.py:78`](test_soak.py#L78 "split")).

`soak.log` holds the image and its sha256, the load, the start, a progress
line about once a minute, the end and the verdict:
`SOAK: PASS hours=<h> cycles=<n>`, or `SOAK: FAIL <why>; hours=<h>
cycles=<n>`.

The release load is `load.steps`, after `setup.steps` once: each cycle
opens Calculator by its name in the Terminal and waits for the
`[TERM-OPEN] Calculator opened` line, raises the Terminal with Ctrl+Alt+T,
waits 6 s, runs `kill calculator` and waits for `[WIN-CLOSE] Calculator
closed`. The Terminal is in front when a cycle begins, so the chord is
never pressed on a Terminal just opened: a load that did, the one step
it took that no nonos-media scene takes, typed its first command into
nothing. A wait
of a cycle counts only a line that cycle printed, never one an earlier
cycle left in the log
([`benchmarks/soak/fresh.py:26`](fresh.py#L26 "until")), so a cycle that opens or closes nothing stops
the soak. Calculator reads no file and opens no connection, so the load
leaves the machine as it found it, and what the soak tests is the system
carrying the same work for a day.

A runner that cannot hold one job for the whole soak runs it in pieces
with the same `--out`. The runner of the row holds a job 2 h, which the
boot, the setup and the state save must fit in too, so a piece is
`--piece-hours 1.75`, and 24 h take 14 pieces, the last 1.25 h. At the end
of a piece the guest is paused and its whole state, memory and devices,
is written to a file through QEMU migration; the next piece starts QEMU
taking that file in and lets the guest run on where it was, so its
uptime, its programs and the load go on as one run
([`benchmarks/soak/checkpoint.py:73`](checkpoint.py#L73 "suspend")). `soak.json` holds the hours, cycles and
pieces so far and the image hash, which every piece checks. A piece that
fails, or a guest QEMU will not save, ends the soak there with its
reason, and no later piece begins it again.

The image of the row is the one test image every boot of the release
runs on, built from main with `make test-image` and written to
`target/dev/tree/target/release/standard-dev/nonos.img`; its stamp,
`target/dev/test-image.json`, names the image and its sha256
([`tools/nonos_test_image/__init__.py:24`](../../tools/nonos_test_image/__init__.py#L24 "STAMP")).
The setup is the walk to the Terminal console that the rows of that image
share, so the soak takes the same first steps as every row. The runs
before it used the city development image of `make dev-image PROFILE=city`.

## Limits

- That QEMU can save this machine, with its TPM and every device the
  image boots with, is shown only by the first piece of a real run: a
  device it cannot migrate ends that piece with the reason QEMU gives.
- The load is an input. A row run states which steps file it used, so a
  pass is a pass under that load and no other.
- A capsule that dies and restarts without a line the image prints, and
  without breaking a step, is not seen. `--fail-text` names such lines
  where the image has them.
- The harness boots under QEMU. A soak on real hardware is a separate run
  on the machine.

## Check it yourself

Each rule of the verdict, the fresh wait and the pieces (`mutants.json`) is
broken in turn in a copy of the directory, and the tests must fail every
time; `test_mutants.py` runs them.

```sh
python3 -m unittest discover -s benchmarks/soak -p 'test_*.py'
make test-image
python3 benchmarks/soak/run.py --image target/dev/tree/target/release/standard-dev/nonos.img \
  --setup benchmarks/soak/setup.steps \
  --steps benchmarks/soak/load.steps --hours 24 [--piece-hours 1.75]
cat target/soak/soak.log
```
