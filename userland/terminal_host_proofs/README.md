# terminal_host_proofs

Host proofs for the pure parts of the terminal capsule ([capsule_terminal](../capsule_terminal/README.md)). Each test target under `tests/` mounts the shipping capsule sources by `#[path]` and checks one part of what the terminal draws or parses; the library holds nothing of its own ([`lib.rs`](src/lib.rs#L2 "terminal")). Shared crates the capsule links, such as `nonos_policy_proto`, `nonos_git` and `nonos_toolkit`, are linked whole so a drift in their interfaces fails here ([`Cargo.toml`](Cargo.toml#L24 "nonos_policy_proto =")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/app_skeleton` (1 file) | [`open_app.rs:12`](tests/open_app.rs#L12 "log_line") |
| `userland/capsule_terminal` (57 files) | [`dev_build_capture.rs:58`](tests/dev_build_capture.rs#L58 "capture"), [`key_timing_host.rs:19`](tests/key_timing_host.rs#L19 "key_timing"), [`neofetch_host.rs:43`](tests/neofetch_host.rs#L43 "format_u64") and 54 more |
| `userland/nonos_shell` (1 file) | [`mounts.rs:19`](tests/flags_host/mounts.rs#L19 "flags") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "terminal") | Empty library; the proofs are the targets under `tests/` |
| [`support.rs`](tests/context_host/support.rs#L17 "Renders"), [`support.rs`](tests/flags_host/support.rs#L17 "specs") | Per-target fixtures: a rendered context line for a fixed user, flag specs for `rm` and `head` |

## What it proves

Counts are per target, including its subdirectory.

- [`layout_host.rs`](tests/layout_host.rs#L25 "bands") (14 tests): the bands tile the window with no gap or overlap, rails and body sum to the width, the rail drops on a narrow window, and a degenerate window does not underflow
- [`rail_host.rs`](tests/rail_host.rs#L26 "disk") (12 tests): rail readings: a store or memory figure with no source is unmeasured rather than zero, memory used is what the kernel handed out, and a lease shown is the one the decoder read
- [`rail_fmt_host.rs`](tests/rail_fmt_host.rs#L23 "addresses") (9 tests): rail formatters: dotted-quad addresses with prefix, Q11 load averages rounded to two places, and a dash for any metric with no source
- [`rail_repaint_host.rs`](tests/rail_repaint_host.rs#L17 "Terminal") (6 tests): a rail sample redraws the window only while the rail or a new value needs it
- [`metrics_host.rs`](tests/metrics_host.rs#L24 "cpu"), [`spark_host.rs`](tests/spark_host.rs#L24 "mounts") (12 tests): rail metric modules and the shipping smoothing pass
- [`userland/terminal_host_proofs/tests/palette_host.rs:29`](tests/palette_host.rs#L29 "filtering"), [`palette_damage_host.rs`](tests/palette_damage_host.rs#L9 "EventOutcome"), [`theme_host.rs`](tests/theme_host.rs#L25 "contrast") (19 tests): palette modules, typing in the palette damaging the whole frame while shell typing damages only the input row, and theme types and profiles
- [`prefs_host.rs`](tests/prefs_host.rs#L26 "clamping") (16 tests): the prefs record: every field round-trips, short, foreign or unknown-version records fall back to defaults, and out-of-range or hostile values are clamped
- [`syntax_host.rs`](tests/syntax_host.rs#L10 "bounds"), [`search_host.rs`](tests/search_host.rs#L9 "edges") (15 tests): input syntax classification and reverse history search
- [`flags_host.rs`](tests/flags_host.rs#L17 "shared"), [`lsflags_host.rs`](tests/lsflags_host.rs#L14 "clusters"), [`lslong_host.rs`](tests/lslong_host.rs#L25 "calendar") (38 tests): the shared short-flag parser (clusters, values, `--`, errors) and the `ls` parser and `ls -l` columns
- [`context_host.rs`](tests/context_host.rs#L28 "context_line") (17 tests): the context line: home shortened to a tilde only for the home itself, hostname fallback and sanitizing, identity request framing and reply decoding
- [`neofetch_host.rs`](tests/neofetch_host.rs#L27 "columns") (10 tests): the neofetch composer, emblem and palette
- [`nox_pull_host.rs`](tests/nox_pull_host.rs#L15 "args_flags") (56 tests): the shipping `nox pull` modules: HTTP request shapes, redirects refused across hosts or to an empty location, and argument parsing
- [`read_caps_host.rs`](tests/read_caps_host.rs#L17 "terminal") (17 tests): whole-file reads (cat, nox read, copy and push, the git store, `<`) take their cap and refuse one byte more
- [`key_timing_host.rs`](tests/key_timing_host.rs#L17 "Terminal") (5 tests): key-to-paint timing starts at a press that asks for a frame and ends at the paint
- [`dev_build_capture.rs`](tests/dev_build_capture.rs#L14 "TAG_STDOUT"), [`open_app.rs`](tests/open_app.rs#L2 "Exercise") (5 tests): a build capture delivers binary stdout and shows diagnostics; the launch command opens an app by its desktop label and a refusal reaches the console

## Run it

```sh
cargo test --manifest-path userland/terminal_host_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 251 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- Only pure functions are covered: no target draws to a surface, reads the keyboard or talks to a live capsule.
- Some targets stand in for neighbours: `layout_host` mirrors `types` as plain data and several targets add a `term` stand-in, so those types are not the shipping ones.
- The command dispatcher, pty and process spawning of the terminal are not exercised.
