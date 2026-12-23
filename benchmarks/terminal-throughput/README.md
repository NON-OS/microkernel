# Terminal throughput

The throughput part of the CMP-TRM row of the 0.9.4 release table: how many
bytes of program output a second the emulation core of the NONOS terminal
turns into a screen, on five fixed workloads, and the same bytes written out
so other terminals can be fed them on the same machine.

## How it works

`nonos_vt` is the emulation core the NONOS terminal draws every tab with.
Its `Term::feed` takes the bytes a program writes, runs them through the
parser and onto the screen
([`userland/nonos_vt/src/term/feed.rs:23`](../../userland/nonos_vt/src/term/feed.rs#L23 "feed")).
This crate times that call alone, on the host.

Five workloads, after the categories terminal benchmarks such as vtebench
use
([`benchmarks/terminal-throughput/src/workload.rs:86`](src/workload.rs#L86 "WORKLOADS")):

| Workload | One step appends |
|---|---|
| dense ascii | a line of 119 printable characters and CR LF, so the screen scrolls |
| sgr churn | a 256-colour foreground and background change before every character |
| cursor motion | a cursor move to a random cell before every character |
| unicode | wide CJK characters, a combining acute after every fourth |
| scroll region | a scroll region set, then a line inside it |

Each is generated from a fixed seed to at least 8 MiB
([`benchmarks/terminal-throughput/src/workload.rs:95`](src/workload.rs#L95 "generate")),
so every machine and every terminal gets the same bytes. A run feeds a new
120 by 40 terminal with the default scrollback of 5000 lines
([`userland/nonos_vt/src/limits.rs:26`](../../userland/nonos_vt/src/limits.rs#L26 "DEFAULT_SCROLLBACK")),
64 KiB at a time, as a pty read delivers
([`benchmarks/terminal-throughput/src/lib.rs:37`](src/lib.rs#L37 "feed_timed")).
One run is untimed. The figure is the median MiB a second of the timed runs,
with the lowest and highest
([`benchmarks/terminal-throughput/src/lib.rs:48`](src/lib.rs#L48 "throughput")).

The tests hold that a fast figure is a real one: each workload, fed the same
way, leaves the screen it should, for example the last line of the dense
text on the screen and earlier lines in scrollback
([`benchmarks/terminal-throughput/tests/workload.rs:38`](tests/workload.rs#L38 "dense_ascii_scrolls")).

`vt-throughput write <dir>` writes each workload to `<dir>/<name>.vt`. To
compare, each other terminal runs `cat <dir>/<name>.vt` in a 120 by 40
window on the same machine, timed from start to exit.

## Limits

- The figure is the core alone. The NONOS terminal also paints and reads a
  pty, so a booted figure is lower; this is its ceiling.
- A `cat` timed in another terminal includes its painting and pty, so it is
  not like with like against this figure. A fair pair is this crate against
  the parser and grid of the other terminal fed the same bytes on the host,
  or both terminals booted with `cat` on the same machine.
- vttest conformance and input latency, the other parts of CMP-TRM, are
  later units.
- The release profile keeps overflow checks, as the release profile of
  `userland/nonos_vt/Cargo.toml` does.

## Check it yourself

Each rule of the workloads and the ranks (`mutants.json`) is broken in turn
in a copy of the crate, and `cargo test` must fail every time;
`test_mutants.py` runs them.

```sh
cargo test --release --manifest-path benchmarks/terminal-throughput/Cargo.toml
python3 -m unittest benchmarks/terminal-throughput/test_mutants.py
cargo run --release --manifest-path benchmarks/terminal-throughput/Cargo.toml -- 5
cargo run --release --manifest-path benchmarks/terminal-throughput/Cargo.toml -- write <dir>
```
