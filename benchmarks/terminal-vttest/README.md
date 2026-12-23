# Terminal conformance with vttest

The conformance part of the CMP-TRM row of the 0.9.4 release table:
vttest, the VT100 to VT520 conformance program, run against the emulation
core of the NONOS terminal on the host, every screen it shows saved as
text, so the same walk in another terminal can be compared screen by
screen.

## How it works

`fetch_pins.sh` fetches vttest 20251205, the newest release on 2026-12-20,
from its upstream archive and refuses it unless its sha256 matches the pin
([`benchmarks/terminal-vttest/fetch_pins.sh:30`](fetch_pins.sh#L30 "vttest_sha")).
`run.py` builds it, and builds `vt-session`
([`benchmarks/terminal-vttest/run.py:41`](run.py#L41 "build")).

`vt-session` is `nonos_vt`, the core every NONOS terminal tab is drawn
with, as the terminal of a program under a pty: what the program writes is
fed to it, and what it answers, such as a device attributes reply, goes
back to the program
([`benchmarks/terminal-vttest/src/lib.rs:41`](src/lib.rs#L41 "serve"),
[`benchmarks/terminal-vttest/tests/session.rs:40`](tests/session.rs#L40 "device_attributes")).
So vttest talks to the real emulator, not to a description of it.

The walk is fixed
([`benchmarks/terminal-vttest/drive.py:83`](drive.py#L83 "walk")): each
test of the main menu that needs no key but RETURN
([`benchmarks/terminal-vttest/drive.py:39`](drive.py#L39 "TESTS")), each
item of a menu inside a test
([`benchmarks/terminal-vttest/drive.py:67`](drive.py#L67 "submenu")),
RETURN wherever vttest asks for it, 0 where an item offers to run again or
a menu is done, and no other key
([`benchmarks/terminal-vttest/drive.py:42`](drive.py#L42 "paused")).
A screen is read once vttest has been quiet 0.4 s on a screen that is not
blank, since a reset test clears the screen and waits before it draws
again ([`benchmarks/terminal-vttest/relay.py:76`](relay.py#L76 "settle")).
Every screen goes to `screens/t<test>-<n>.txt`. A test that stops on a
screen the walk cannot answer saves it as `t<test>-stop.txt` and says so.

On 2026-12-21, at the commit that added this harness, the walk gave 100
screens over 10 tests on the host, the same bytes on two runs.

## The xterm reference

`run.py --terminal xterm` makes the same walk in xterm 414, the terminal
vttest was written against, built from its pinned release and run under
Xvfb at 80 by 24, allowed to switch to 132 columns, printing the whole
screen rather than only a scrolling region a test has set
([`benchmarks/terminal-vttest/xterm_ref.py:35`](xterm_ref.py#L35 "XTERM_RESOURCES"),
[`benchmarks/terminal-vttest/xterm_ref.py:52`](xterm_ref.py#L52 "walk")).
What vttest writes goes to xterm, and only xterm answers it; `nonos_vt`
reads the screen alongside only to choose the next key, so both terminals
get the same keys
([`benchmarks/terminal-vttest/relay.py:87`](relay.py#L87 "Tee")). At each
screen xterm is asked to print its screen as text, and a screen whose
print never came is left out rather than filled from the next
([`benchmarks/terminal-vttest/xterm_walk.py:40`](xterm_walk.py#L40 "PRINTS")).

`compare.py` then counts, per test, the screens both terminals reached and
how many are the same characters in the same cells, and names each that
differs
([`benchmarks/terminal-vttest/compare.py:51`](compare.py#L51 "compare")).
On 2026-12-21, on the host: 98 screens reached by both, 76 equal, 22
different, among them the 132-column mode `nonos_vt` does not take, the
identity each terminal reports (VT200 family for `nonos_vt`, VT400 for
xterm), the width of double-width lines and DEC protected areas.

## Limits

- Test 5 (keyboard) and test 12 (setup) are not walked: the first needs
  keys pressed and judged, the second changes the run.
- Items that ask for keys are passed with RETURN alone, and menus are
  walked one level deep, so a deeper menu of test 11 is left by its 0.
- The screens are text: what each cell holds, not its colour or rendition.
- A terminal that reports another identity is offered other menu items,
  so after such a reply the two walks can reach different screens: a
  difference counted, not a fault of the walk.
- xterm prints nothing in VT52 mode here, so the first two screens of
  test 7 have no xterm side.
- The booted NONOS terminal is a later unit.

## Check it yourself

Each rule of the comparison, the print split and the pause reader
(`mutants.json`) is broken in turn in a copy of the directory, and the
tests must fail every time; `test_mutants.py` runs them.

```sh
cargo test --release --manifest-path benchmarks/terminal-vttest/Cargo.toml
python3 -m unittest discover -s benchmarks/terminal-vttest -p 'test_*.py'
bash benchmarks/terminal-vttest/fetch_pins.sh <pins>
python3 benchmarks/terminal-vttest/run.py --pins <pins> --out <nonos>
python3 benchmarks/terminal-vttest/run.py --pins <pins> --terminal xterm --out <xterm>
python3 benchmarks/terminal-vttest/compare.py <nonos>/screens <xterm>/screens
```
