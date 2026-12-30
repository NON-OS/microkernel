# Application start on NONOS

The NONOS side of the CMP-APP row: each application of the GNOME list
(`apps.json`) that NONOS has, opened on the one test image every boot of
the release runs on, and timed from the same key as on GNOME.

## How it works

`nonos_run.py` boots the test image of `make test-image` fresh for each
repetition, as the GNOME side boots its image, and walks it to the
Terminal console by the walk the rows of the test image share
([`benchmarks/soak/setup.steps`](../soak/setup.steps)). At the console it
types the name the launcher lists each application under and presses
Return; the figure runs from that Return to the first
`[APP] <title>: first frame at` line the application says on the serial
([`benchmarks/app-start/nonos.py:87`](nonos.py#L87 "first frame")). It
then ends the application in Processes, found there by its service name,
and waits for its `[WIN-CLOSE]` line, so the next open is a new process. An
application that says no first frame in 60 s, or a window that does not
close, stops the walk of that boot and is counted, never timed.

The applications and their GNOME rows: Files (Files), Editor (Text
Editor), Calculator, Settings, Processes (System Monitor), Video (Videos),
Browser (Web) and Image Viewer, last because the launcher lists it as an
application opened with a file. Console has no row here: the Terminal is
already open when the walk begins.

## Limits

- The serial carries no time of its own, so the figure is the host clock
  around a read of the log every 10 ms: good to that, and to the time
  QEMU takes to write the line.
- On GNOME a figure ends on the first frame of the picture that then
  holds; here it ends on the first frame the application presents. Both
  are the first frame of the opened window, not the same event.
- No figure exists until a booted run on the one image records one, with
  its machine and KVM or TCG.

## Check it yourself

```sh
python3 -m unittest benchmarks/app-start/test_nonos.py
make test-image
python3 benchmarks/app-start/nonos_run.py --image target/dev/tree/target/release/standard-dev/nonos.img --reps 5
cat target/app-start-nonos/summary.md
```
