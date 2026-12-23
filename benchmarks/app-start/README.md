# Application start on GNOME

The first part of the CMP-APP row of the 0.9.4 release table: GNOME, the
desktop each NONOS application is compared against on the same machine,
pinned and booted, a way to see every screen of it, and a timed walk
through it that waits for each page.

## How it works

`fetch_pins.sh` fetches the GNOME OS 51.2 install image, the stable release
on 2026-12-21, and refuses it unless its sha256 matches the pin. GNOME
publishes no sum beside the image, so the pin is the sha256 of the file as
fetched that day
([`benchmarks/app-start/fetch_pins.sh:29`](fetch_pins.sh#L29 "iso_sha")).
The image is the one GNOME Boxes installs from: GNOME offers no disk image
for virtual machines, so a session has to be installed from it once.

`explore.py` boots the image under UEFI with the q35 machine, accelerator,
CPU model, 4 GB and 4 CPUs of the other guests
([`benchmarks/app-start/explore.py:44`](explore.py#L44 "main")), with the
firmware `nix run .#qemu` names, or the system copy outside the flake
([`benchmarks/app-start/guest.py:41`](guest.py#L41 "firmware")). It
saves a screenshot every few seconds and sends keys and clicks at the
times given
([`benchmarks/app-start/steps.py:24`](steps.py#L24 "parse_key")).
The installer answers Return only in the field that has focus, so its
buttons take clicks: a USB tablet in the guest, and the pointer moved to
the pixel on the tablet axes and pressed through QMP
([`benchmarks/app-start/screen.py:71`](screen.py#L71 "click")). Boot
time differs between emulation and KVM, and from run to run (the Welcome
page took 6 minutes under emulation on 2026-12-22, and longer beside
another guest), so the step times can count from the first screenshot in which a given pixel has a given
colour, such as the white of the installer window at 640,100 once its
Welcome page shows
([`benchmarks/app-start/steps.py:52`](steps.py#L52 "matches")). Each
screendump becomes a PNG only when it is a whole 8-bit PPM; a cut one
stops the run
([`benchmarks/app-start/screen.py:35`](screen.py#L35 "png")). It
measures nothing: its pictures are what the installer and session steps of
the timing harness are written from.

`run.py` boots the image fresh for each repetition, 5 by default, and
walks it through a steps file
([`benchmarks/app-start/run.py:59`](run.py#L59 "one")). A step is a click, a key, typed
text or a wait, and no step is timed from boot: a wait ends at the first
frame, read every 0.1 s, in which a pixel has a given colour or a box of
the screen has changed from the frame before the last action and then
held for a given time, so a flicker on the way is not taken; a button
whose place moves is found by its colour, the accent blue of the button
GNOME offers next, and pressed at the centre of the pixels near that
colour ([`benchmarks/app-start/screen.py:81`](screen.py#L81 "find"))
([`benchmarks/app-start/walk.py:52`](walk.py#L52 "wait")). Each labelled wait is a
figure, counted from the action before it; `summary.md` gives its median
and range over the repetitions, written after each one, and a wait that
times out stops that walk, counted, with the frame it stopped on.
`setup.json` walks the installer through the pages a KVM walk showed on
2026-12-22 at 7e66c4357: Welcome, Typing, Privacy, Time Zone, About You,
Password and All done, then presses Start Using and times the desktop to
its first frame that holds for 5 s, once the setup title is gone: the setup window closes, then GNOME
opens its welcome tour and an Install window a few seconds later, so a
shorter hold took a quiet moment between the two for the desktop, 0.22 s
in one KVM run against 4.98 s in the next. Alt+F4, twice, then closes the
tour and the Install window, each step free to find nothing there. A page
whose Next click is lost, as one was while a page still loaded, gets its
click once more, and that figure is labelled apart.
A page counts only once the title in its header differs from the page
before and the window then holds, so a frame of the transition is never
taken for the page. A change of up to 200 pixels is no change: GTK blinks
the text caret of a focused field for 10 s after the last key, and a wait
that took the blink for drawing timed every page with a text field at
about 10.2 s in a KVM run on 2026-12-22, against 0.23 s for the one
without; those figures are not kept. The city is London, United Kingdom, the second match
for "london" in the location list GNOME searches, chosen by keyboard.
In the same boot, each application of `apps.json`, the GNOME counterpart
of a NONOS application, is started from the overview: Super, its name
typed, Return, and the time from Return to the first frame of its window
that holds for 2 s, then Alt+F4
([`benchmarks/app-start/apps.py:31`](apps.py#L31 "steps")). An application that does not start
stops its own walk, kept with its frame, and is closed if it opened, and
the next one still runs. Before each application, Escape leaves the
overview the session starts in, where Alt+F4 closes nothing, and Alt+F4
twice closes any window still open, since the welcome tour comes up
after setup; before the first application this is done twice, 15 s
apart, since the Install window comes up later still. The summary gives the host load average at the start and
after each repetition: other work on the host stalls the guest, and in
one run under a load of 52 on 24 threads the Welcome page took twice as
long and a stalled screen passed for the desktop, so such a run is not
kept. System Monitor redraws its graphs every second,
so its window counts as holding while up to 50000 pixels change.

The figures, with the machine, commit, command and date of each run, are
in [results.md](results.md).

## Limits

- Under emulation, without KVM, the Welcome page took 6.6 to 8.4 minutes in
  three boots on 2026-12-22, and `setup.json` ran to its last step once,
  but the installer drew slowly enough for GNOME to show that it was not
  responding, and the page layout moved between boots. A wait that takes
  any change of the window cannot tell a page from such a dialog, so no
  figure is kept from emulation, and the waits still need a check of
  which page shows, made from the screenshots of a KVM walk.
- An application start counts from Return, so it holds the overview
  closing as well as the application drawing its window; the NONOS side
  is to be timed from the same key.
- The application list holds the GNOME counterparts expected on GNOME OS
  51.2, not yet seen on a booted image; one it lacks shows as stopped,
  never as fast.
- macOS and Windows, the other two systems of the row, need machines of
  their own.

## Check it yourself

```sh
python3 -m unittest benchmarks/app-start/test_explore.py benchmarks/app-start/test_screen.py \
  benchmarks/app-start/test_walk.py benchmarks/app-start/test_caret.py benchmarks/app-start/test_setup.py \
  benchmarks/app-start/test_retry.py benchmarks/app-start/test_apps.py benchmarks/app-start/test_run.py
bash benchmarks/app-start/fetch_pins.sh <pins>
python3 benchmarks/app-start/explore.py --pins <pins> --minutes 20 --every 5
python3 benchmarks/app-start/run.py --pins <pins> --reps 5 [--apps none]
```
