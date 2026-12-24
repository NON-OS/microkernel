# nonos-city-gate

The gates of the City, measured on a booted development image, never on the
host. Run from the repository root after
`tools/nonos-dev-image --profile city`, which builds the City with its
development features (`city-frametime,city-recorder,city-agora`).

## Frame rate

    tools/nonos-city-gate --size 1920x1080 --out gate/gate-1920x1080.json --smp 4

Boots the image in QEMU (`nix run .#qemu`, KVM where the host has it),
waits for the desktop, opens the City from the Terminal and leaves it on
Watch over the 16-agent recorded log. A Terminal opens on its street, so
the gate first steps into its console with Ctrl+` and waits for the
`[WORLD] stepped: the shell in front` line (`console.py`) before it types
`city`; the `--showcase` run opens every app the same way. After `--warm` seconds (120) it
takes two `[CITY-FT]` lines `--window` seconds (300) apart and writes:

- `per_second`: paints over the milliseconds the City spent painting, by
  its own uptime clock;
- `shown_per_second`: paints over the wall time between the two lines,
  what reaches the screen;
- the window size, the paints, the QEMU command.

The serial log (`.serial.log`) and every `[CITY-FT]` line (`.lines.txt`)
are kept beside `--out`. The gate is 60 shown per second.

## Motion off

Every gate takes `--motion off`: once the City is open the gate presses Z,
which holds the decoration of the City (smoke, steam, a climbing figure) still
whatever the Motion setting of the desktop says, and waits for the City
`[CITY-MOTION] off` line before it counts or shoots. A gate run shoots each
look with motion on (the default) and off.

## Recorder

    tools/nonos-city-gate --recorder --size 1920x1080 --out gate/recorder.json

Returns to the live city, waits `--live` seconds (90), rewinds 30 s,
forks, opens the fork from the recordings list and reads the `[CITY-REC]` verdict of the City: whether the fork replayed from `/home/.city` is the
live city at the record the saved file ends on. Any other outcome fails
the run.

## Agora

    git worktree add --detach ../city-peer HEAD
    tools/nonos-city-gate --agora --peer-at ../city-peer --net nat --size 1920x1080 --out gate/agora.json

Boots two guests of the same image, each from its own checkout (the QEMU
wrapper keeps its disks and QMP socket under the checkout `target/qemu`),
both with the network. The host needs a QEMU user network that reaches the
internet: the cities go through net.nym to the Nym mixnet.

1. The first city opens its Agora panel and opens itself to visitors, and
   says its address on the serial line (`[CITY-AGORA] address`).
2. That address is typed into the Terminal of the second guest, copied with
   Ctrl+Shift+C, and the line cleared; the second City is opened from it.
3. The second city pastes the address (P) and greets (G); the first greets
   back, so each knows the log of the other.
4. The second visits (V). The run passes when the first city says it served
   its log and the second says it made the visit of that log, proven
   through a record.

Each guest serial log and `[CITY-AGORA]` lines are kept, the second
beside `--out` with `.peer`.

## Art directions

    tools/nonos-city-gate --shots --size 3840x2160 --out gate/shots.json --smp 4

Opens the City over its 16-agent recorded log and, after `--warm` seconds,
takes a screendump of each look it can draw (the model city, the neon
megacity, the Blueprint schematic), pressing D between them. The shots are
`shots-<look>-<size>.png` beside `--out`; the key line on each names its
look.

## The `--showcase` run

```
tools/nonos-city-gate --showcase --size 1920x1080 --out gate/showcase
tools/kvm-host/city-showcase.sh <commit> --apps=files,settings,lock --text-size=largest
```

Shoots the desktop, then each screen one judged screendump at a time:
by default the City with its Agora and receipt panels, the Terminal and
the base apps; with `--apps` the ones named, from processes, files, audio,
video, calculator, editor, store, about, browser, terminal, wallet,
settings, launchpad, city and lock (`showcase_apps.py`), the lock last.
Each opens as a user opens it: a name typed in a Terminal, Super+Space for
the Launchpad (`showcase_apps.py:40`), which shows only on a `desktop-dock` build as no image
turns it on (`userland/capsule_desktop_shell/Capsule.mk:33-40`), Super+L for the lock. `--text-size largest` first sets the text size in Settings by the keys a user presses and goes on only once
Settings says on the serial line that it stored it. A screen that does not
come about is a FAILED row naming its step, and an index with no shot in
it is refused.

## Input latency

    tools/nonos-city-gate --latency --size 1920x1080 --out gate/latency.json

Turns the frame trace of the compositor on and moves the pointer through QMP.
Each frame that shows a move says two spans. Posted to flip, in
milliseconds, runs from the kernel post of the input to the frame handed
out. Router to flip, in nanoseconds, runs from the input router
cycle-counter reading as it took the input from the ring of the kernel to the
same frame; it is there only where the clock page of the kernel lets user code
read the counter. Router to flip starts at the receipt of the router, so it is
the router and the share of the compositor and never end to end. The gate
prints the p50, p99 and max of each.

`--mem 256M` boots the guest with that much memory, given to the QEMU
wrapper as is; without it the guest has the default of the wrapper. On a
small machine:

    tools/nonos-city-gate --latency --smp 1 --mem 256M --size 1280x800 --out gate/latency.json

`tools/kvm-host/radio-latency.sh <commit>` boots that twice on the KVM host:
once with no radio and once with the radio of the host that
`NONOS_RADIO_DEVICE` names, whose Wi-Fi driver scans in the background as
the pointer moves. The trace times pointer moves; keys are not traced.

## Exit

0 with the result printed as JSON; 1 with the reason when the image does
not boot, the City does not open, a line does not come or a check fails.

## Tests

    python3 -m unittest discover -s tools/nonos_city_gate -t tools -p 'test_*.py'

They read the lines in the form the capsule writes them
(`userland/capsule_city/src/city/frametime.rs`, `userland/capsule_city/src/city/recorder_lines.rs`,
`userland/capsule_city/src/city/agora_lines.rs`) and check the
arithmetic and the refusals. The static checks and the flake checks
run them.
