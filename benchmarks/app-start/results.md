# CMP-APP results, GNOME

The GNOME side of the CMP-APP row, each run with the machine, commit,
command and date. The method is in [README.md](README.md).

## The row, GNOME side

> GNOME OS 51.2 under KVM on an AMD Ryzen 9 7900, 4 CPUs and 4 GB, five
> fresh boots at c85f0f6b3 on 2026-12-22, a second five at c2a254065
> within 0.15 s of it. Setup: the installer Welcome page 15.6 s after
> boot, each setup page 0.2 to 0.7 s after Next, the desktop held 5.4 s
> after Start Using. From Return in the overview to the first frame of
> the window that holds for 2 s: Image Viewer 0.45 s, Videos 0.45 s,
> Calculator 0.57 s, Text Editor 0.67 s, Settings 0.67 s, System Monitor
> 0.71 s, Files 1.27 s, Web 1.73 s; Console pending. The NONOS, macOS
> and Windows sides are pending.

An application start counts from Return in the overview, so it holds the
overview closing as well as the window drawing; the NONOS side is to be
timed from the same key.

## 2026-12-22, c2a254065

The same machine, image and command, the host load average 7.9 to 9.7
over the run on 24 threads. Seconds, median of 5:

| Step | Seconds |
|---|---|
| boot to the Welcome page | 19.53 |
| each setup page | 0.22-0.67 |
| Start Using to a desktop that holds 5 s | 5.56 |

| Application | Seconds |
|---|---|
| Files | 1.13 |
| Text Editor | 0.66 |
| Calculator | 0.45 |
| Settings | 0.67 |
| System Monitor | 0.71 |
| Image Viewer | 0.44 |
| Videos | 0.56 |
| Web | 1.60 |
| Console | not yet timed |

Console, the first application, stopped in all five boots: the tour and
the overview were gone, but the Install GNOME OS window stood in front.
The eight after it ran 5 of 5 after the same clearing steps, so that
window comes up around the start of the first walk.

## 2026-12-22, c85f0f6b3

GNOME OS 51.2 booted from its pinned image under KVM on an AMD Ryzen 9
7900, a guest of 4 CPUs and 4 GB,
`python3 benchmarks/app-start/run.py --pins <pins> --reps 5`, every boot
fresh. Seconds, median of 5 (range where it is wide):

| Step | Seconds |
|---|---|
| boot to the Welcome page | 15.58 (15.06-26.23) |
| Welcome to Typing | 0.44 |
| Typing to Privacy | 0.22 |
| Privacy to Time Zone | 0.68 |
| Time Zone to About You | 0.33 |
| About You to Password | 0.34 |
| Password to All done | 0.45 |
| Start Using to a desktop that holds 5 s | 5.35 (4.59-5.80) |

Each application timed from Return in the overview to the first frame of
its window that held for 2 s, 5 of 5 each:

| Application | Seconds |
|---|---|
| Files | 1.27 (0.79-2.97) |
| Text Editor | 0.67 |
| Calculator | 0.57 |
| Settings | 0.67 |
| System Monitor | 0.71 |
| Image Viewer | 0.45 |
| Videos | 0.45 |
| Web | 1.73 (1.60-2.86) |
| Console | not yet timed |

Console was the first application of each walk, and in all five boots
the welcome tour GNOME opens on first login, and its Install window, came
up after the setup walk had closed what was open and stood over the
overview, so its walk stopped. A run of setup alone, `--apps none`, gave
the same steps within a few hundredths of a second and the desktop in
4.43 s (4.29-4.95).
