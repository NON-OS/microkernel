# Desktop records

The figures the NONOS desktop is held to: input to photon, the frame time of
each City look, an app start, and the City at 4K and 60 frames a second.
Each is measured on a booted image with one command, against a target, and
recorded here with the commit, the size and the image it ran on. The
platform figures (boot, install, network, storage) are in
[Platform records](../platform/records.md), taken the same way.

## How a record is taken

- On a booted development image under QEMU with KVM, never a host model of
  the code. A figure from a host run of the renderer is a guide to a change,
  not a record.
- Each figure with a spread gives p50, p99 and the largest, as the line that
  carries it prints them.
- A run under TCG, or one whose line does not come, is not a record.
- The City figures run over the 16-agent recorded log, after `--warm`
  seconds (120, [`tools/nonos_city_gate/__main__.py:58`](../../tools/nonos_city_gate/__main__.py#L58 "--warm")), so every look draws the same city.

## Records

| Record | Command | Target | Last measured |
|---|---|---|---|
| Input to flip, posted to flip, 1080p | `tools/nonos-city-gate --latency --size 1920x1080 --out gate/latency.json` | p50 at most 4 ms, p99 at most 16 ms | p50 3 ms, p99 11 ms, max 12 ms at b83055f45c |
| Input to flip, router to flip | the same run | p50 at most 2 ms, p99 at most 12 ms | not yet |
| Input to photon | a camera on a real panel, beside the run above | p50 at most 25 ms, p99 at most 40 ms on a 60 Hz panel | not yet |
| Frame time, each look, 1080p, motion on | `tools/nonos-city-gate --direction neon-noir --size 1920x1080 --out gate/neon-noir` | p50 at most 8 ms, p99 at most 16 ms | not yet |
| Frame time, each look, 1080p, motion off | the same with `--motion off` | p50 at most 6 ms, p99 at most 12 ms | not yet |
| Frame time, each look, 4K, motion on | the same at `--size 3840x2160` | p99 at most 16 ms | not yet |
| The City at 4K 60, shown per second | `tools/nonos-city-gate --size 3840x2160 --out gate/gate-3840x2160.json --smp 4` | at least 60 | not yet |
| The City at 4K, the heap at the peak of any look | the [CITY-SLOW] line of the run above | at most three quarters of the 128 MiB heap | not yet |
| App start, the Terminal, spawn to first frame | `tools/nonos-records --linux 1` | p50 at most 150 ms | not yet |

## Where each figure comes from

**Input to flip.** The latency gate turns on the frame trace of the
compositor (Ctrl+Alt+Shift+F) and moves the pointer 240 times through QMP ([MOVES](../../tools/nonos_city_gate/latency.py#L29 "MOVES")).
For each frame that shows a move the compositor prints ([line.rs](../../userland/compositor/src/frame_pacer/trace/line.rs#L74 "posted_to_flip_ms"))

```
[FTRACE] # input frame=7 posted_to_flip_ms=12 posted_to_flip_ns=11500000
```

Posted to flip runs from the post of the input by the kernel, in
milliseconds, to the frame handed out. Router to flip runs from the cycle
counter the input router reads as it takes the batch from the input ring of
the kernel, in nanoseconds; it is there only where the clock page lets user
code read the counter, and it starts at the router, so it is the share of
the router and the compositor and never end to end
([nonos-city-gate](../../tools/nonos_city_gate/README.md#input-latency)).

**Input to photon.** Input to flip is the software share. The scan-out of
the display and the response of the panel come after the flip, and only a
camera filming the pointer and the panel together measures them. Until a
camera run is written here, this row stays empty.

**Frame time per look.** With `city-frametime` the City prints, every 60
paints,

```
[CITY-FRAMES] last 60 paints: p50_ms=4 p99_ms=11 max_ms=13 at 1920x1080
```

([frametime.rs](../../userland/capsule_city/src/city/frametime.rs#L20 "CITY-FRAMES")). The direction gate reaches
each look with D and keeps the spread of the last paints with each shot, so
one run gives the ASCII, neon and model looks and the street frame. The
slowest paint of each 60 also prints, split by part ([frame_slow.rs](../../userland/capsule_city/src/city/frame_slow.rs#L64 "CITY-SLOW")):

```
[CITY-SLOW] slowest of the last 60: ms=19 look_ms=12 grade_ms=5 rest_ms=2 heap_mapped_kb=98304 at 3840x2160
```

so a p99 past its target names whether the look, the grade, or the rest of
the paint (the HUD, the display, time descheduled) took it.

**The City at 4K 60.** The frame rate gate takes two `[CITY-FT]` lines ([frametime.rs](../../userland/capsule_city/src/city/frametime.rs#L78 "CITY-FT"))
`--window` seconds (300, [`tools/nonos_city_gate/__main__.py:59`](../../tools/nonos_city_gate/__main__.py#L59 "--window")) apart and gives paints per second by the clock of
the City and shown per second by the wall; the record is shown per second.
The heap figure is the largest `heap_mapped_kb` any `[CITY-SLOW]` line of
the run gives. The host test `heap_4k` ([`userland/city_proofs/tests/frames/main.rs:46`](../../userland/city_proofs/tests/frames/main.rs#L46 "heap_4k")) holds the
same bound on every look at 3840x2160 without a boot; a refused heap growth
says itself on the log as `[HEAP] refused` with the largest free block.

**App start.** Under `nonos-launch-trace` the kernel writes one line for
each launch that reaches its first frame, its phases in microseconds ([launch_trace/line.rs](../../src/kernel_core/process_spawn/capsule_spawn/launch_trace/line.rs#L26 "LAUNCH")):

```
[LAUNCH] app.terminal pid=12 cert=410 manifest=388 ... frame=8120 total=41500 end=frame
```

`tools/nonos-records` reads each name as `first_frame.<name>` in
`records.json` ([launch.py](../../tools/nonos_records/launch.py#L37 "FIRST")): the spread of `total` over the boot, then the median over
the boots. The Terminal opens once a boot, on the walk to `linux true`, so
`--runs 5` gives five starts.
