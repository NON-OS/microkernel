# City on one core

The City on the slowest machine it meets: one core and a plain framebuffer
(ramfb, no GPU). `one_core.py` boots the image with `tools/nonos-drive` on
that machine and runs the steps the `city-run` row of the test image runs
([`city-run.steps`](../../userland/city_proofs/boot/city-run.steps#L1 "The City opened")):
the City from a clean start, five minutes of play, then closed. It judges
the serial log with the pass lines of the test image's rows
([`one_core.py:43`](one_core.py#L43 "PASS")) and writes one line:

    CITY-ONE-CORE: PASS paint_fps=<f> at <w>x<h>
    CITY-ONE-CORE: FAIL <why>

## Run it

```sh
make test-image
python3 benchmarks/city/one_core.py --image <the test image> --out target/city-one-core
```

`paint_fps` is the City's own count from its last `[CITY-FT]` line, which
needs the City built with its `city-frametime` development feature.
`test_one_core.py` holds the verdict on logs written in the test.

## Limits

- One run on one machine: it says whether the City plays there, and its
  paint rate there, not a spread across runs.
- It is not a row of the test image: one core is a machine no other row
  shares, so it would cost a boot of its own.

## The small machine, on the host

`small_machine.py` runs the timing the proofs keep for the City and the
desktop, each pinned to one core and under an address-space limit of
256 MiB, the memory of the smallest profile: the City at its busiest view
([`busy_view.rs`](../../userland/city_proofs/examples/busy_view.rs#L1 "The City at the busiest view")),
each look drawn and graded at 1920x1080 and 3840x2160, and the desktop's
chrome painted again after a menu click
([`repaint.rs`](../../userland/desktop_screen_proofs/examples/repaint.rs#L1 "The chrome after a click")),
at 1920x1080, 2560x1440 and 3840x2160. Beside each program it says its peak
resident memory and whether it ran within the limit.

```sh
python3 benchmarks/city/small_machine.py --core 0
```

`test_small_machine.py` holds its lines on output written in the test.

On a 4-core x86-64 host, one core, before and after the City's grade took
a row at a time (median and 90th percentile, ms):

| what | before | after |
|---|---|---|
| Model city 3840x2160 | 96.0, 142.6 | 44.0, 51.7 |
| Blueprint 3840x2160 | 83.1, 88.3 | 36.3, 49.7 |
| ASCII city 3840x2160 | 81.6, 93.2 | 30.2, 32.6 |
| Neon megacity 3840x2160 | 14.8, 15.3 | 6.2, 6.4 |
| Model city 1920x1080 | 20.7, 34.8 | 10.8, 12.2 |
| desktop chrome 3840x2160 (mean, 99th) | 6.1, 6.6 | 6.9, 8.0 |
| City peak resident memory | 86.5 MiB | 86.6 MiB |
| desktop peak resident memory | 41.2 MiB | 41.3 MiB |

Both ran within 256 MiB before and after. The desktop's chrome was not
changed; its two runs differ by what the host did meanwhile.

It is the host: no compositor copy, no wait for the display, no kernel,
and one run of each. A booted run is `one_core.py`.
