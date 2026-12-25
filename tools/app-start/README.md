# app-start

`run.sh` measures how long each app takes from its start to its first
frame on the host build. For each app, the test `tests/start_time.rs` in
its screen proof crate makes the app with `new()` and paints its first
frame at the size its manifest asks for, 15 times. The test body is shared,
in [`measure.rs`](measure.rs). The first run is the cold start; the other
14 give the warm median.

```
tools/app-start/run.sh                 # wall time on 1 core and on 8
tools/app-start/run.sh --cores "1 4"   # other core counts
tools/app-start/run.sh --count         # instructions, under callgrind
```

A start on the host leaves out what only a booted system does: loading the
capsule and its first message from the compositor. It holds what the app
itself does before its first frame: its state, its fonts, its art and the
paint. The desktop is timed the same way: the shell's context built as its
setup builds it after login, and its first frame painted whole at 1920x1080
([`start_time.rs`](../../userland/desktop_screen_proofs/tests/start_time.rs#L17 "desktop")).

## Before and after

Measured on a host with 4 CPUs. The 8-core run was pinned to the 4 the
host had; paint runs on one thread, so the core count does not change the
figures.

Instructions are the steady figure: the same on every run of one build.
Each is the instructions of one start, in millions, from `--count`.

| App | Before | After | Change |
|---|---|---|---|
| Settings | 32.5 | 15.6 | -52% |
| Processes | 26.1 | 22.0 | -16% |
| Terminal | 26.3 | 22.6 | -14% |
| Files | 16.8 | 15.3 | -9% |
| Markdown viewer | 2.0 | 1.9 | -8% |
| Editor | 14.0 | 13.3 | -5% |
| Image viewer | 1.8 | 1.7 | -4% |

## The desktop after login

The shell's start to its first frame, on one core, the median of seven
runs of each build in turn (microseconds), and the instructions of all 15
starts of one run, in millions, without the test's own two screen buffers:

| | cold | warm | instructions |
|---|---|---|---|
| before | 5702 | 6252 | 616 |
| after | 3482 | 2219 | 426 |

The first frame is painted before the shell's surfaces are registered with
the compositor, so on a single backing each, and a frame drawn on a single
backing was drawn on a frame the size of the screen made and zeroed on the
heap, then copied over, to keep a composite from reading it half drawn. No
composite reads a surface not yet registered: such a frame is now drawn in
place ([`frame.rs`](../../userland/capsule_desktop_shell/src/render/chrome/frame.rs#L70 "in place")),
and no heap frame is made at all (a test holds it). The next step was the
NØNOS mark in the bar, scaled once from its 512x556 source for the first
frame: its mean now passes over clear pixels and weighs each column once
([`blit_mean.rs`](../../userland/capsule_desktop_shell/src/render/blit_mean.rs#L31 "mean")).
The same pixels, every golden of the desktop unchanged.

Wall time, warm median in microseconds. The host is shared, so a figure
can move by a fifth between runs of the same build.

| App | Before, 1 core | After, 1 core | Before, 4 | After, 4 |
|---|---|---|---|---|
| Settings | 2186 | 1194 | 2105 | 1250 |
| Processes | 2307 | 2061 | 2515 | 2087 |
| Terminal | 2024 | 1692 | 1966 | 1823 |
| Files | 1445 | 1383 | 1538 | 1396 |
| Editor | 1640 | 1928 | 1451 | 1821 |
| Markdown viewer | 79 | 62 | 105 | 115 |
| Image viewer | 68 | 72 | 98 | 81 |

The three slowest starts were Processes, Settings and Terminal. Two changes
cut them, and every check stays as it was:

- The toolkit remembers the glyph id a face gives each character, and the
  kerning of each glyph pair a face was asked for. Text asked a font table
  for both on every character it measured and drew, and asked two faces for
  each character it fell back from.
- The city the Terminal opens on counts the runs of each image before it
  writes one, fills only the runs that have a colour, and reads its art a
  row at a time rather than a pixel at a time.
