# Soak

The harness of the SOAK row of the 0.9.4 release table: a booted image
under a repeated load for a set number of hours, 24 for the row, and a
verdict of whether it ran the whole time without a crash.

## How it works

`run.py` boots an image the way `tools/nonos-drive` does and repeats a
steps file, one cycle of the load, until the hours are up
([`benchmarks/soak/run.py:52`](run.py#L52 "main")). The load is a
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
[`benchmarks/soak/test_soak.py:76`](test_soak.py#L76 "split")).

`soak.log` holds the image and its sha256, the load, the start, a progress
line about once a minute, the end and the verdict:
`SOAK: PASS hours=<h> cycles=<n>`, or `SOAK: FAIL <why>; hours=<h>
cycles=<n>`.

## Limits

- The load is an input. A row run states which steps file it used, so a
  pass is a pass under that load and no other.
- A capsule that dies and restarts without a line the image prints, and
  without breaking a step, is not seen. `--fail-text` names such lines
  where the image has them.
- The harness boots under QEMU. A soak on real hardware is a separate run
  on the machine.

## Check it yourself

```sh
python3 -m unittest benchmarks/soak/test_soak.py
python3 benchmarks/soak/run.py --image IMG --steps LOAD --hours 24
cat target/soak/soak.log
```
