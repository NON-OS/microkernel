# capsule_wasm_spec

The WebAssembly core spec tests (release row O-R7) on NONOS. wasm3 runs them
on Linux with its own driver, `test/run-spec-test.py` (v0.5.0), which starts
`wasm3 --repl` and sends each assertion of the suite `.json` files to it.
This capsule is that driver in Rust, so it runs where no Python starts
programs: the same commands, the same blacklist, the same "fp" comparison of
values and the same `spec-test.log` lines, so the two logs hold together by
the source line of the assertion (`cd tools && python3 -m nonos_wasm_spec compare
LINUX_LOG NONOS_LOG`).

One difference in how the REPL is read. wasm3 writes its prompt to stdout
and its answers to stderr, and Python reads both merged into one pipe. A
NONOS child writes its stderr to its stdout pipe, and a Linux child keeps the
two apart, so after each command the driver sends `:nonos-mark`, a command
wasm3 does not know; its `Error: no such command`, on whichever stream it
comes, ends the answer of that command. What the driver judges is the same
text.

## The suite

`wasm-core-testsuite` (tag `opam-1.1.1`), as
`userland/nonos_wasm/spec/run.sh` pins it for the Linux run. The store carries
it as one file, `/usr/share/wasm-spec/core.bundle`: every `core/*.json` and
each module a `module` command loads (`tools/nonos_wasm_spec bundle`). The
flake makes it from the suite fetched at that commit by its hash.

## Running it

    userland/capsule_wasm_spec/run.sh

builds a development image with spawn_proof and wasm, `[store] wasm_spec`
on, boots it under QEMU and writes `target/wasm-spec/spec-test.log` from the
serial log. On Linux the same driver runs against any `wasm`:

    wasm_spec --exec PATH_TO_WASM --bundle core.bundle

Each log line is printed after `wasm-spec: `; `NONOS wasm spec START` and
`NONOS wasm spec DONE: ...` bound the run.

## Tests

`cargo test --release` holds each piece to what the Python driver does with
the same input (values written as `formatValueFloat` writes them, verdicts,
the blacklist) and drives the REPL against a stand-in that speaks wasm3
protocol, a crash and a hang included.
