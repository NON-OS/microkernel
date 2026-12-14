# Desktop

The figures the NONOS desktop is held to: input to flip and input to photon, the frame time of each
City look, the City at 4K and 60 frames a second, and the start of an app. Each is taken on a
booted development image under QEMU with KVM by one command, against a stated target; a host run or
a TCG run is not a record ([records](records.md)).

## Pages

| Page | What it holds |
|---|---|
| [Desktop records](records.md) | how a record is taken, each record with its command, target and last measurement, and where each figure comes from |

## How a figure is read

- **Input to flip.** The compositor prints one `[FTRACE] # input` line for each frame that shows a
  move, with the milliseconds from the post of the input to the flip
  ([`line.rs:74`](../../userland/compositor/src/frame_pacer/trace/line.rs#L74 "posted_to_flip_ms")).
- **The gate.** `tools/nonos-city-gate --latency` moves the pointer through QMP and reads those lines
  ([`run_latency`](../../tools/nonos_city_gate/latency.py#L32 "run_latency"),
  [nonos-city-gate](../../tools/nonos_city_gate/README.md)).

## Related

- [Design system](../userland/design-system/) and [the system specification](../design/system.md):
  the colours, sizes, motion and widgets every screen draws with.
- [The City](../userland/city/): the desktop view the frame time and 4K figures measure.
- [Platform records](../platform/records.md): boot, install, network and storage, taken the same way.

## Limits

- Of the nine records, only input to flip, posted to flip, at 1080p has a measurement; the
  others read "not yet" ([records](records.md)).
- Input to photon needs a camera on a real panel; no such run is written
  ([records](records.md)).
- Row DS-5, 60 frames per second on every screen, is open
  ([design rows](../release/0.9.4/design.md)).

## Check it yourself

On a host with KVM and a development image built:

```
tools/nonos-city-gate --latency --size 1920x1080 --out gate/latency.json
cd userland/compositor_proofs && cargo test
```
