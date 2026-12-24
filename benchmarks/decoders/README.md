# Decoder speed

How long the browser's image and font paths take on fixed inputs, measured
on one commit against another on the same machine, to show what a change
to a decoder costs.

## How it works

`run.py` exports the two commits with `git archive`, copies `speed.rs`
into the `capsule_browser_proofs` tests of each, and builds both in release
([`benchmarks/decoders/run.py:104`](run.py#L104 "main")). Both decode one
directory of inputs taken from the second commit
([`benchmarks/decoders/run.py:37`](run.py#L37 "INPUTS")), so a file that
one commit lacks or changed does not move a figure. The two then run in
turns, a round at a time, and each round swaps which side goes first
([`benchmarks/decoders/run.py:77`](run.py#L77 "order")): on a shared
machine the second run of a round measured slower whatever it ran.

`speed.rs` times thirteen cases, each the median of 15 to 400 runs after
three to warm up:

| Case | What it decodes |
|---|---|
| `png_desktop_1600x1000`, `png_banner_2000x666` | two PNGs of the tree, RGBA and RGB |
| `jpeg_setup` | a baseline JPEG of the loader art |
| `webp_lossy`, `webp_lossless` | the WebP fixtures of the proofs |
| `svg_boot_steps`, `svg_market_logo` | two SVGs of the tree |
| `svg_dashed_paths` | 400 dashed paths of 50 segments, made by the harness |
| `svg_filled_curves_use` | 60 translucent curves used five times, made by the harness |
| `font_raster_14px`, `_48px`, `_160px` | 336 characters of NotoSans drawn with the glyph cache cleared |
| `woff2_jetbrains_install` | the JetBrains Mono WOFF2 unpacked and installed |

The table gives, per case, the median of the rounds on each side and the
change ([`benchmarks/decoders/run.py:64`](run.py#L64 "table")). Run the
same commit as both sides first: what that table shows is the noise of the
machine, and a change smaller than it says nothing.

    python3 benchmarks/decoders/run.py --before REV --after HEAD [--rounds 4]
    python3 benchmarks/decoders/run.py --before HEAD --after HEAD
    python3 -m unittest benchmarks/decoders/test_run.py

## Figures

On 2026-12-24, in a cloud container of 4 vCPU (Intel Xeon at 2.10 GHz),
Linux 6.18.44, rustc 1.94.0-nightly of 2026-01-15, the bounds of that day
against the tree before them: `df6818a6d` (main at 00:00 UTC) against
`d4b946dd2`, three rounds.

| Case | Before | After | Change |
|---|---|---|---|
| png_desktop_1600x1000 | 81.731 ms | 76.759 ms | -6.1% |
| png_banner_2000x666 | 32.813 ms | 32.418 ms | -1.2% |
| jpeg_setup | 88.247 ms | 87.571 ms | -0.8% |
| webp_lossy | 0.121 ms | 0.120 ms | -0.3% |
| webp_lossless | 0.033 ms | 0.033 ms | -0.9% |
| svg_boot_steps | 22.739 ms | 22.591 ms | -0.7% |
| svg_market_logo | 1.158 ms | 1.150 ms | -0.7% |
| svg_dashed_paths | 178.840 ms | 178.902 ms | +0.0% |
| svg_filled_curves_use | 46.958 ms | 47.178 ms | +0.5% |
| font_raster_14px | 0.312 ms | 0.304 ms | -2.7% |
| font_raster_48px | 0.461 ms | 0.464 ms | +0.6% |
| font_raster_160px | 2.818 ms | 2.743 ms | -2.6% |
| woff2_jetbrains_install | 4.011 ms | 4.026 ms | +0.4% |

The same machine, the same commit on both sides, four rounds in turns,
moved each case between -3.6% and +3.6%: no case is slower by more than
that noise.

## Limits

- Not a browser figure: no page is fetched or laid out, only each decoder
  on bytes already in memory.
- One machine at a time; figures of two machines do not compare.
