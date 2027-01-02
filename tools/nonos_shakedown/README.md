# Shakedown

Five tests of a booted NONOS, run from the keyboard: a script sends keys to
the machine one at a time and names the line the system must print for each.
Every test has a boot of its own, from power on through setup to the
Terminal, and passes only when every step of its script happened
([`tools/nonos_shakedown/run.py:33`](run.py#L33 "one")).

```sh
tools/nonos-shakedown --list
tools/nonos-shakedown --image nonos.img --package-drive packages.img --out DIR
```

The image is a development image (`make test-image`), since a release image
says nothing on its serial port. The two Linux tests need its packages drive
and are recorded as skipped without it.

## What a run leaves

| File | What it holds |
|---|---|
| `README.md` | the checkout, the image by its sha256, the host, each result and every picture |
| `results.json` | the same, for a program |
| `<test>/*.png` | the screen at each `shot:` step, as the machine drew it |
| `<test>/serial.txt` | the whole serial log of that boot |
| `<test>/stuck.txt` | for a failure, the step it stopped at and the state of the processors |

A failure is recorded like a pass, with the step it stopped at, and a run in
which nothing passed is no success
([`tools/nonos_shakedown/record.py:20`](record.py#L20 "passed")). A record
is never written over another.

## Recorded runs

| Run | Checkout | Result |
|---|---|---|
| [2027-01-02](results/2027-01-02/README.md) | `05351bd1fd` | 5 passed, 0 failed, 0 skipped |

## Adding a test

Put the script in `steps/`, open it with a comment that says what it shows,
and name it in `ORDER`
([`tools/nonos_shakedown/scripts.py:12`](scripts.py#L12 "ORDER")). The steps
are those of `tools/nonos-drive`. The keys are sent by the script; what the
screen and the log show is the work of the running system.
