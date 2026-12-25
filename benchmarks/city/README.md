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

### Five windows open

`small_machine.py` also runs the desktop with five windows open: the
compositor composing them as a person drags, scrolls, types in and raises
them ([`five_windows.rs`](../../userland/compositor_proofs/examples/five_windows.rs#L1 "five windows open")),
and the shell repainting its chrome the way it does for a menu, a change of
focus, a window closed and opened, and whole
([`five_windows.rs`](../../userland/desktop_screen_proofs/examples/five_windows.rs#L1 "five windows open")).
On the same host, one core (median and 99th percentile, ms; the shell's
mean and 99th):

| what | 1920x1080 | 3840x2160 |
|---|---|---|
| compositor, the front window dragged | 0.59, 0.91 | 2.28, 5.13 |
| compositor, the back window dragged | 0.54, 1.10 | 1.86, 4.65 |
| compositor, a window raised | 0.36, 0.46 | 1.62, 2.11 |
| shell, a menu opened or closed | 0.96, 1.20 | 2.31, 3.16 |
| shell, focus moved | 0.36, 0.45 | 1.44, 1.59 |
| shell, the whole chrome | 2.28, 2.54 | 6.15, 7.19 |

Every frame is well inside one at 60 Hz. What does not fit a 256 MiB
machine at 3840x2160 is memory: the compositor's canvas, the shell's four
surface backings and its back frame, and the wallpaper are each 31.6 MiB,
about 221 MiB before a window opens. Each program here ran within 256 MiB
(peak resident: compositor 138.7 MiB, the windows' and the screen's buffers
in it; shell 65.2 MiB).

The shell no longer keeps that back frame on a surface of two backings, as
it is booted: every primitive that writes pixels keeps to the rows a paint
may change ([`clip.rs`](../../userland/toolkit/src/paint/clip.rs#L17 "rows a paint may change")),
so a part of the frame is drawn in its band straight on the hidden backing,
and a whole frame on it too ([`band_frame.rs`](../../userland/capsule_desktop_shell/src/render/band_frame.rs#L17 "band of rows")).
That leaves about 190 MiB before a window opens. Run the way it is booted,
two backings a surface and every frame taken
([`five_windows_booted.rs`](../../userland/desktop_screen_proofs/examples/five_windows_booted.rs#L17 "as it is booted")),
under the 256 MiB limit on one core (mean and 99th, ms; heap past the four
backings, MiB):

| what, 3840x2160 | before | after |
|---|---|---|
| a menu opened or closed | 13.13, 14.58 | 2.32, 2.62 |
| focus moved | 12.72, 14.52 | 1.15, 1.22 |
| a window closed and opened | 12.84, 14.05 | 1.15, 1.30 |
| the whole chrome | 14.72, 17.11 | 9.88, 11.31 |
| heap past the backings | none: the heap refused it | none |

Before, the heap refused the 31.6 MiB back frame at 3840x2160 under the
limit, so every repaint there was drawn whole; at 1920x1080 it held 7.9 MiB
for it, and holds none now. Peak resident fell from 154.7 to 147.0 MiB. With
no limit the whole chrome at 3840x2160 takes about 1 ms more than when it was
drawn on the back frame (10.2 against 9.1 ms): the desk and the chrome each
draw on their own hidden backing where they shared the one frame before.

### Ten windows open

With ten windows open the compositor composes each scene within a quarter
of a frame at 60 Hz
([`ten_windows.rs`](../../userland/compositor_proofs/examples/ten_windows.rs#L17 "ten windows open"),
the desk of [`five.rs`](../../userland/compositor_proofs/src/bench/five.rs#L17 "as many as asked")
with ten), on one core under the 256 MiB limit (median and 99th, ms):

| what | 1920x1080 | 3840x2160 |
|---|---|---|
| the front window dragged | 0.54, 0.93 | 2.13, 4.32 |
| the back window dragged | 0.49, 1.14 | 1.77, 4.65 |
| the front window resized | 0.36, 0.75 | 1.52, 4.42 |
| a window raised | 0.39, 0.88 | 1.88, 3.89 |

A drag reaches the screen in the frame that follows it. The compositor's
own heap is its canvas, 7.9 and 31.6 MiB; the apps' surfaces and the screen
are mapped on a booted machine. The program counted a resize's new surface,
which the app makes before it lets the old one go, as the compositor's, and
said 38.3 MiB at 3840x2160; the count now starts after the apps' step.

The slowest frame was the first: ten windows that have just opened, each
read whole for opacity, pixel by pixel. The read now joins a row's alpha
32 pixels at a time and tests it once
([`compose.rs`](../../userland/compositor/src/frame_pacer/compose.rs#L237 "every_alpha_255")),
with the same answer (the median of five runs, ms, one core, 256 MiB):

| | 1920x1080 | 3840x2160 |
|---|---|---|
| before | 7.90 | 31.85 |
| after | 6.17 | 23.22 |

A window presented whole on every frame, as a scroll or a resize may be, is
read the same way each time.

When memory is too short for the kernel to map a window, the compositor no
longer takes it for a window whose app is gone, which it drops after 60
paints. It keeps it, goes on drawing every other window, and draws it as
soon as it maps; the log says once that a window waits and once that every
window shows again
([`short_note.rs`](../../userland/compositor/src/state/attach/short_note.rs#L17 "waits")).

The slowest step was the shell's: Alt+Tab drew the whole chrome again on
each press, and with ten windows in the strip that took 24 to 27 ms at
3840x2160, past a frame at 60 Hz. It now draws the strip's band alone, where
it was and where it is
([`repaint.rs`](../../userland/capsule_desktop_shell/src/server/repaint.rs#L63 "repaint_strip")):
5.6 to 6.1 ms at 3840x2160, and 2.4 to 2.8 ms at 1920x1080 where it took 4.8
to 6.8 ms (mean of each run, one core).

### Eight cores and one

The compositor composes on one thread, whatever the machine has: its only
other thread is the watchdog of its loop, which reads atomics and takes no
lock, and the compositor takes none itself. So on eight cores a 4K frame
takes what it takes on one. The frame can be split: each band's covers are
found first on one thread
([`compose.rs`](../../userland/compositor/src/frame_pacer/compose.rs#L125 "band_covers")),
since finding them may read a window for opacity, and then each band
paints only its own rows from what it only reads, so bands may be painted
at once and joined before the frame is shown
([`many.rs`](../../userland/compositor_proofs/src/bench/many.rs#L17 "many threads")).
The same pixels as one frame on one thread, a test says, for a desk and a
drag on 1 to 8 threads. On the host, which has four cores
([`many_cores.rs`](../../userland/compositor_proofs/examples/many_cores.rs#L17 "many cores"),
median and 99th, ms, the median of three runs, threads started each frame):

| threads | a whole frame at 3840x2160 | the front window dragged |
|---|---|---|
| 1 | 6.62, 8.76 | 1.87, 3.74 |
| 2 | 2.33, 4.78 | 1.00, 1.89 |
| 4 | 1.61, 3.30 | 0.74, 2.05 |
| 8 on four cores | 1.94, 2.74 | 0.87, 1.41 |

A booted compositor cannot take this up yet: a process cannot ask how many
cores there are, and a worker waiting for the next frame can only spin,
which takes a core from the compositor itself on a machine of one, or
sleep, for 2 ms at a time, longer than most of a frame.

### No graphics card

With no graphics card the processor composes every frame and copies it to
the firmware's framebuffer; Settings says so on Appearance, under Displays
(`Graphics`). Four things a person does, on one core
([`no_gpu.rs`](../../userland/compositor_proofs/examples/no_gpu.rs#L17 "no graphics card")):
a window dragged and resized, the switcher stepped and a key typed, on the desk of five
windows under the shell's chrome, which covers the screen as the shell
submits it
([`no_gpu.rs`](../../userland/compositor_proofs/src/bench/no_gpu.rs#L17 "the chrome")).
The compositor's share, composing and the copy to the framebuffer (median
and 99th, ms, the median of three runs):

| what | 1024x768 | 1920x1080 | 3840x2160 |
|---|---|---|---|
| a window dragged | 0.28, 0.43 | 0.75, 1.28 | 2.72, 6.60 |
| a window resized | 0.20, 0.37 | 0.50, 1.00 | 2.11, 5.57 |
| the switcher stepped | 0.09, 0.16 | 0.27, 0.35 | 1.05, 1.38 |
| a key typed | 0.01, 0.01 | 0.01, 0.03 | 0.03, 0.07 |

The chrome is a fifth of a drag's frame at 3840x2160 (2.18 ms median
without it) and more than half the switcher's, for it lies over everything
composed. The copy is measured into memory here; a real framebuffer is
written over the bus and is slower, so these are the least a frame costs.

The slowest step was the shell's own, the switcher's strip: each press drew
every card's icon again from its mask, worked out pixel by pixel
(the shell drew its icons through `draw_mask`, past the toolkit's kept set).
It now draws them from the masks the toolkit works out once for each size
([`badge.rs`](../../userland/capsule_desktop_shell/src/render/icons/badge.rs#L57 "art")),
the same pixels: a press with ten windows in the strip (mean, ms, one core)

| | 1024x768 | 1920x1080 | 3840x2160 |
|---|---|---|---|
| before | 1.93 | 3.46 | 5.72 |
| after | 0.62 | 1.47 | 3.67 |

and the same holds for the desktop's own icons.

A resize costs the app more than the compositor: at each size the window's
frame and all its content are drawn again before anything is composed.
For the Settings window resized from its corner, a step a frame
([`resize_no_gpu.rs`](../../userland/settings_screen_proofs/examples/resize_no_gpu.rs#L17 "resize")),
the frame takes 0.38 ms at 1024x768 and 1.6 ms at 3840x2160, the content
several times that. Over a quarter of the content's work went to the panel sizes:
asked for dozens of times a frame, each time they measured all eleven
sidebar labels for the widest. They now measure them once for each display
scale and text size
([`metrics.rs`](../../userland/capsule_settings/src/settings/ui/metrics.rs#L102 "widest entry")),
the same pixels. The content of a resize step (median and 99th, ms, one
core, the median of seven runs each)

| | 1024x768 | 3840x2160 |
|---|---|---|
| before | 2.19, 3.44 | 3.77, 7.20 |
| after | 1.47, 2.28 | 2.75, 5.27 |

and 28% fewer instructions for twenty steps at both sizes, frame included.

What remained of the content was mostly text measured. A pair of letters
that does not kern, most of them, no longer works out the face's scale
([`kern.rs`](../../userland/toolkit/src/font/ttf/gpos/kern.rs#L44 "kern_px")),
and a character's glyph is looked up once, not again after its face is found
([`fallback.rs`](../../userland/toolkit/src/font/ttf/fallback.rs#L29 "face_for")):
both for every app that measures text. A card's head is measured once a
paint, not three times, and a note is broken into lines by halving over
its spaces
([`note_wrap.rs`](../../userland/capsule_settings/src/settings/ui/note_wrap.rs#L42 "lines_at")),
on the same words as before. The same pixels; the content of a resize step
(median and 99th, ms, one core, the median of seven runs each, both builds
run in turn)

| | 1024x768 | 3840x2160 |
|---|---|---|
| before | 1.19, 1.93 | 2.36, 3.93 |
| after | 0.81, 1.34 | 1.99, 4.20 |

and 8% fewer instructions for twenty steps; the 99th at 3840x2160 is within
the noise of the shared host. The two tables were run at different times,
so compare within a table, not across. A larger table of kerning pairs
would save as much again, but it is heap the glyph cache does not count,
and the browser's test that the cache's heap is all accounted for
([`held.rs`](../../userland/capsule_browser_proofs/tests/glyph_heap/held.rs#L47 "held"))
fails with it; it stays at 512 pairs a face.

The window's frame is mostly its shadow, a ring of rounded outlines, and
most of that was a square root for every pixel of every corner. A pixel is
whole or empty unless it lies within a pixel of the curve, and comparing
the squared distance says which, exactly
([`radius.rs`](../../userland/toolkit/src/paint/radius.rs#L45 "coverage")):
the root is taken only on the curve, for every rounded thing the toolkit
draws. The same pixels; the frame of a resize step (median and 99th, ms,
one core, the median of seven runs each)

| | 1024x768 | 3840x2160 |
|---|---|---|
| before | 0.33, 0.47 | 1.39, 2.27 |
| after | 0.28, 0.40 | 1.12, 1.59 |
