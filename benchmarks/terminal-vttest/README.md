# Terminal conformance with vttest

The conformance part of the CMP-TRM row of the 0.9.4 release table:
vttest, the VT100 to VT520 conformance program, run against the emulation
core of the NONOS terminal on the host, every screen it shows saved as
text, so the same walk in another terminal can be compared screen by
screen.

## How it works

`fetch_pins.sh` fetches vttest 20251205, the newest release on 2026-12-20,
from its upstream archive and refuses it unless its sha256 matches the pin
([`benchmarks/terminal-vttest/fetch_pins.sh:28`](fetch_pins.sh#L28 "vttest_sha")).
`run.py` builds it, and builds `vt-session`
([`benchmarks/terminal-vttest/run.py:40`](run.py#L40 "build")).

`vt-session` is `nonos_vt`, the core every NONOS terminal tab is drawn
with, as the terminal of a program under a pty: what the program writes is
fed to it, and what it answers, such as a device attributes reply, goes
back to the program
([`benchmarks/terminal-vttest/src/lib.rs:41`](src/lib.rs#L41 "serve"),
[`benchmarks/terminal-vttest/tests/session.rs:40`](tests/session.rs#L40 "device_attributes")).
So vttest talks to the real emulator, not to a description of it.

The walk is fixed
([`benchmarks/terminal-vttest/drive.py:158`](drive.py#L158 "walk")): each
test of the main menu that needs no key but RETURN
([`benchmarks/terminal-vttest/drive.py:42`](drive.py#L42 "TESTS")), each
item of a menu inside a test
([`benchmarks/terminal-vttest/drive.py:142`](drive.py#L142 "submenu")),
RETURN wherever vttest asks for it, 0 where an item offers to run again or
a menu is done, and no other key
([`benchmarks/terminal-vttest/drive.py:117`](drive.py#L117 "paused")).
A screen is read once vttest has been quiet 0.4 s on a screen that is not
blank, since a reset test clears the screen and waits before it draws
again ([`benchmarks/terminal-vttest/drive.py:88`](drive.py#L88 "settle")).
Every screen goes to `screens/t<test>-<n>.txt`. A test that stops on a
screen the walk cannot answer saves it as `t<test>-stop.txt` and says so.

On 2026-12-21, at the commit that added this harness, the walk gave 100
screens over 10 tests on the host, the same bytes on two runs.

## Limits

- Test 5 (keyboard) and test 12 (setup) are not walked: the first needs
  keys pressed and judged, the second changes the run.
- Items that ask for keys are passed with RETURN alone, and menus are
  walked one level deep, so a deeper menu of test 11 is left by its 0.
- The screens are text: what each cell holds, not its colour or rendition.
- The comparison terminal, xterm walked the same way, and the booted NONOS
  terminal are later units.

## Check it yourself

```sh
cargo test --release --manifest-path benchmarks/terminal-vttest/Cargo.toml
python3 -m unittest benchmarks/terminal-vttest/test_drive.py
bash benchmarks/terminal-vttest/fetch_pins.sh <pins>
python3 benchmarks/terminal-vttest/run.py --pins <pins>
```
