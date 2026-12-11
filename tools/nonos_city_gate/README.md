# nonos-city-gate

The gates of the City, measured on a booted development image, never on the
host. Run from the repository root after
`tools/nonos-dev-image --profile city`, which builds the City with its
development features (`city-frametime,city-recorder`).

## Frame rate

    tools/nonos-city-gate --size 1920x1080 --out gate/gate-1920x1080.json --smp 4

Boots the image in QEMU (`nix run .#qemu`, KVM where the host has it),
waits for the desktop, opens the City from the Terminal and leaves it on
Watch over the 16-agent recorded log. After `--warm` seconds (120) it
takes two `[CITY-FT]` lines `--window` seconds (300) apart and writes:

- `per_second`: paints over the milliseconds the City spent painting, by
  its own uptime clock;
- `shown_per_second`: paints over the wall time between the two lines,
  what reaches the screen;
- the window size, the paints, the QEMU command.

The serial log (`.serial.log`) and every `[CITY-FT]` line (`.lines.txt`)
are kept beside `--out`. The gate is 60 shown per second.

## Recorder

    tools/nonos-city-gate --recorder --size 1920x1080 --out gate/recorder.json

Returns to the live city, waits `--live` seconds (90), rewinds 30 s,
forks, opens the fork from the recordings list and reads the `[CITY-REC]` verdict of the City: whether the fork replayed from `/home/.city` is the
live city at the record the saved file ends on. Any other outcome fails
the run.

## Exit

0 with the result printed as JSON; 1 with the reason when the image does
not boot, the City does not open, a line does not come or a check fails.

## Tests

    python3 -m unittest discover -s tools/nonos_city_gate -t tools -p 'test_*.py'

They read the lines in the form the capsule writes them
(`src/city/frametime.rs`, `src/city/recorder_lines.rs`) and check the
arithmetic and the refusals. The static checks and the flake checks
run them.
