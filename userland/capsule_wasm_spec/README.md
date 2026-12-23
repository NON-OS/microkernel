# capsule_wasm_spec

The WebAssembly core spec tests (release row O-R7) on NONOS. On Linux, wasm3 runs them with its own driver, `test/run-spec-test.py` (v0.5.0), which starts `wasm3 --repl` and sends each assertion of the suite `.json` files to it. This capsule is that driver in Rust, so it runs where no Python starts programs [`userland/capsule_wasm_spec/src/main.rs:5-9`](src/main.rs#L5-L9 "//! The WebAssembly core spec tests"): the same commands, the same blacklist, the same `fp` comparison of values and the same `spec-test.log` lines, so the two logs hold together by the source line of each assertion (`cd tools && python3 -m nonos_wasm_spec compare LINUX_LOG NONOS_LOG`). It is a development capsule only [`userland/capsule_wasm_spec/Capsule.mk:28`](Capsule.mk#L28 "CAPSULE_DEV_ONLY").

## What it runs

| Piece | Behaviour | Source |
|---|---|---|
| Arguments | `wasm_spec [--exec WASM] [--bundle FILE] [--timeout SECONDS]`; defaults `wasm`, `/usr/share/wasm-spec/core.bundle` and 30 s | [`userland/capsule_wasm_spec/src/main.rs:12`](src/main.rs#L12 "//!   wasm_spec [--exec WASM")], [`userland/capsule_wasm_spec/src/main.rs:34`](src/main.rs#L34 "let (mut exe, mut path, mut timeout)") |
| Bundle | magic `NONOS-WASM-SPEC 1`, then per file a name and its bytes, each length a little-endian u32, in name order | [`userland/capsule_wasm_spec/src/bundle.rs:5-7`](src/bundle.rs#L5-L7 "//! The suite as one file"), [`userland/capsule_wasm_spec/src/bundle.rs:9`](src/bundle.rs#L9 "const MAGIC") |
| Suite file | `:init`, each module loaded, each invoke judged; the `assert_invalid` family is not run, as in the Python driver | [`userland/capsule_wasm_spec/src/suite/mod.rs:5`](src/suite/mod.rs#L5 "//! One .json of the suite") |
| Blacklist | three fnmatch patterns: `float_exprs.wast` NaN bit patterns, all of `imports.wast`, and `names.wast` modules with a NUL | [`userland/capsule_wasm_spec/src/suite/blacklist.rs:9-12`](src/suite/blacklist.rs#L9-L12 "pub const SKIPPED") |
| Values | floats to 6 (f32) or 10 (f64) places with trailing zeros dropped, Python exponent form when too long, any NaN as `nan:any` | [`userland/capsule_wasm_spec/src/value/mod.rs:5-9`](src/value/mod.rs#L5-L9 "//! Values as the run-spec-test.py") |
| Verdict | read from the `Result:`, `Error: [trap]` or `Error:` lines and held to what the assertion wants | [`userland/capsule_wasm_spec/src/verdict.rs:5-7`](src/verdict.rs#L5-L7 "//! One assertion judged") |
| JSON | read without a dependency; keys kept in order, numbers kept as text | [`userland/capsule_wasm_spec/src/json/mod.rs:5-6`](src/json/mod.rs#L5-L6 "//! The JSON the files") |

### Reading the REPL

wasm3 writes its prompt (`wasm3> `) to stdout and its answers to stderr, and Python reads both merged into one pipe. A NONOS child writes its stderr to its stdout pipe, and a Linux child keeps the two apart, so after each command the driver sends `:nonos-mark`, a command wasm3 does not know; its `Error: no such command`, on whichever stream it comes, ends the answer of that command [`userland/capsule_wasm_spec/src/repl/mod.rs:17-19`](src/repl/mod.rs#L17-L19 "const PROMPT"). Only the end of stdout counts as a crash, and a REPL that does not answer within the timeout is stopped [`userland/capsule_wasm_spec/src/repl/read.rs:5-10`](src/repl/read.rs#L5-L10 "//! Reading the answer"); the next command starts it again with the module it had [`userland/capsule_wasm_spec/src/repl/send.rs:5`](src/repl/send.rs#L5 "//! One command sent").

## What it prints and how a run is judged

`NONOS wasm spec START` opens the run, then the version line of the REPL, `Running <file>` for each `.json`, and each `spec-test.log` line after `wasm-spec: ` [`userland/capsule_wasm_spec/src/main.rs:45`](src/main.rs#L45 "NONOS wasm spec START"), [`userland/capsule_wasm_spec/src/main.rs:31`](src/main.rs#L31 "const LINE"). The last line is `NONOS wasm spec DONE: <ok> ok of <run> run, <failed> failed, <skipped> skipped`, and the exit status is 1 when any assertion failed [`userland/capsule_wasm_spec/src/main.rs:67-70`](src/main.rs#L67-L70 "NONOS wasm spec DONE: {} ok"). A bundle that does not read ends the run at once with `DONE: <path>: <error>` [`userland/capsule_wasm_spec/src/main.rs:49`](src/main.rs#L49 "Err(e) => return println!"). The run is judged by holding its `spec-test.log` against a Linux run of the Python driver, assertion by assertion, with `nonos_wasm_spec compare`.

## The suite

`wasm-core-testsuite` at tag `opam-1.1.1`, as `userland/nonos_wasm/spec/run.sh` pins it for the Linux run, the checkout held to a commit and a sha256 digest over `core/` [`userland/nonos_wasm/spec/run.sh:44-46`](../nonos_wasm/spec/run.sh#L44-L46 "SPEC=opam-1.1.1"). The store carries it as one file, `/usr/share/wasm-spec/core.bundle` [`tools/nix/store.json:176`](../../tools/nix/store.json#L176 "/usr/share/wasm-spec/core.bundle"), made by `tools/nonos_wasm_spec bundle` [`userland/capsule_wasm_spec/Capsule.mk:38`](Capsule.mk#L38 "WASM_SPEC_BUNDLE :="); the flake makes the same file from the suite fetched by its hash [`tools/nix/capsules.nix:471`](../../tools/nix/capsules.nix#L471 "wasmSpecBundle = ").

## Build and boot

The capsule asks CoreExec, IPC, Memory and FileSystem, plus ProcessSpawn to start `wasm` [`userland/capsule_wasm_spec/Capsule.mk:21-23`](Capsule.mk#L21-L23 "CoreExec | IPC"). A development image carries it with `[store] wasm_spec = true` [`tools/nix/image.nix:103`](../../tools/nix/image.nix#L103 "s.wasm_spec or false"), and `spawn_proof` starts it after its own checks and the std suite, printing `NONOS wasm spec EXIT: <status>` [`userland/capsule_spawn_proof/src/wasm_spec.rs:25-30`](../capsule_spawn_proof/src/wasm_spec.rs#L25-L30 "pub fn run").

```sh
userland/capsule_wasm_spec/run.sh [LINUX_LOG]
wasm_spec --exec PATH_TO_WASM --bundle core.bundle
```

`run.sh` sets `[store] linux = false`, `media = false` and `wasm_spec = true` in `nonos.toml` and puts the file back on every exit [`userland/capsule_wasm_spec/run.sh:44`](run.sh#L44 "trap restore EXIT"), [`userland/capsule_wasm_spec/run.sh:59`](run.sh#L59 "for key, value in"), builds a development image with `nonos-capsule-spawn-proof` and `nonos-capsule-wasm` [`userland/capsule_wasm_spec/run.sh:65-66`](run.sh#L65-L66 "python3 tools/nonos-dev-image"), boots it under QEMU with 4 vCPUs until the DONE line, bounded by `BOOT_TIMEOUT` (default 3600 s) and `QEMU_MEM` (default 4G) [`userland/capsule_wasm_spec/run.sh:68-69`](run.sh#L68-L69 "nix run .#qemu"), and writes `target/wasm-spec/spec-test.log` from the serial log; with `LINUX_LOG` it runs the compare [`userland/capsule_wasm_spec/run.sh:72-75`](run.sh#L72-L75 "tr -d"). The second command runs the same driver on Linux against any `wasm`.

A booted run of 2026-12-22 at `ff4c727590` (tree `a7f8ed74b78f8f45af9a3454a5006e7a6efe71cf`, QEMU with KVM) ends `NONOS wasm spec DONE: 16518 ok of 16518 run, 0 failed, 235 skipped`, serial log sha256 `a4a570e30d631f88dfef7586be0c13bb5c58e72216bfb4248aa485acfc27d51e`, `spec-test.log` sha256 `c938ca43966319c8454c0509e38b418a419bef560dba9168e0cb432829f80454`. The Python driver over the host build of the same `wasm` gives the same: 16518 of 16518, the same 235 skipped. The skips are those of the driver, on either machine: `assert_unlinkable` 95 and `register` 10 are not run, an invoke that names a module 84 and a `get` action 11 are not sent, and the blacklist takes 35. wasm3 0.5.0 links no module to another, so those assertions have nothing to run on: of the 95 modules `assert_unlinkable` names, it loads 56 with no error, on Linux as on NONOS. The 5 `Warning: Error: memory allocation failed` lines, after `align.wast:866` and around `elem.wast:81` to 143, came from modules whose first element segment is empty (`binary-leb128.5`, `elem.0`, `elem.10` to `elem.12`), which wasm3 refused on Linux too; [`empty-elem.patch`](../nonos_wasm/patches/empty-elem.patch) loads them, and a host run with it has none of these lines and the same 16518.

## Host tests

`cargo test --release` holds each piece to what the Python driver does with the same input, and drives the REPL against a shell stand-in that speaks the wasm3 protocol [`userland/capsule_wasm_spec/src/tests/mod.rs:5`](src/tests/mod.rs#L5 "//! Host tests"):

| Module | Holds |
|---|---|
| `tests/value.rs` | floats as Python `formatValueFloat` writes them, every NaN as one, fields escaped as sent, results read as `parseResults` reads them [`userland/capsule_wasm_spec/src/tests/value.rs:11-64`](src/tests/value.rs#L11-L64 "fn floats_as_python_writes_them") |
| `tests/verdict.rs` | values and traps judged as `runInvoke`, anything but a crash for an action, log lines as `spec-test.log` [`userland/capsule_wasm_spec/src/tests/verdict.rs:15-51`](src/tests/verdict.rs#L15-L51 "fn values_and_traps") |
| `tests/parse.rs` | suite JSON, the bundle read and a wrong magic refused, blacklist patterns as fnmatch [`userland/capsule_wasm_spec/src/tests/parse.rs:10-50`](src/tests/parse.rs#L10-L50 "fn json_as_the_suite_writes_it") |
| `tests/repl.rs` | commands answered, a crash and a hang recovered, answers read with stderr on stdout as on NONOS [`userland/capsule_wasm_spec/src/tests/repl.rs:45-63`](src/tests/repl.rs#L45-L63 "fn commands_answered_crashes_and_hangs_recovered") |

`nix flake check` runs them as `proofs-capsule_wasm_spec`: the manifest asks for the test lane [`userland/capsule_wasm_spec/Cargo.toml:10`](Cargo.toml#L10 "test-lane = true"), listed in [`tools/nix/test-lanes.json:42`](../../tools/nix/test-lanes.json#L42 "userland/capsule_wasm_spec"), and the lane runs `cargo test --release` with overflow checks on [`tools/nix/checks.nix:151`](../../tools/nix/checks.nix#L151 "cargo test --frozen --release --config") and clippy with `-D warnings` over all targets [`tools/nix/checks.nix:112`](../../tools/nix/checks.nix#L112 "cargo clippy --frozen --release --all-targets"). The Python `compare` and `bundle` tools have their own unit tests in the flake [`tools/nix/checks.nix:372`](../../tools/nix/checks.nix#L372 "tools/nonos_wasm_spec").
