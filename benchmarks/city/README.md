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
