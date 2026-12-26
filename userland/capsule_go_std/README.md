# capsule_go_std

The tests of the Go standard library on a booted NONOS, `go test std` in
batches: `go-std`, one program per batch that holds the tests of the
packages of that batch, compiled ahead on the build machine by the
toolchain of the port (`userland/nonos_go`, `GOOS=nonos`) and run one
package after another by its runner. The build, the runner, the choice of
packages and their checks are in `userland/nonos_go/std`; this directory
holds the capsule declaration. This page is for someone building a
development image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-go-std` (`tools/nix/config.nix`
refuses the feature outside a development image).

`[store] go_std` in `nonos.toml` names the batches of
`userland/nonos_go/std/batches.txt` an image carries: `go_std = 3` (or
`"3"`) one, `go_std = "5-10"` a range, `go_std = [5, 6, 7]` a list
([`tools/nonos_go_std/spec.py:41`](../../tools/nonos_go_std/spec.py#L41 "parse"); make takes one, `GO_STD_BATCH=K`,
default 1). The first batch is the tool `go-std`; each further batch K is
the store capsule `go-std-K`, a variant of go-std with its certificate,
capabilities and one endpoint pair ([`tools/nonos_seal/go_std.py:54`](../../tools/nonos_seal/go_std.py#L54 "prepare")),
started with `install go-std-K resume`. One go-std program runs at a
time. More than one batch is for a development image with
`nonos-capsule-go-std` alone; a batch outside `batches.txt`, a batch
named twice or an empty list stops the build with its reason. The runner
of batch K writes the directory of a package under `/tmp/go-std-K`,
enters it and runs the tests of the package as `go test -short -v`
would, the output of the tests into `/tmp/go-std-K.out`. The records go to the
Terminal: `RUN N PACKAGE`, then `PASS PACKAGE (P passed, S skipped)` or
`FAIL PACKAGE (exit E, ..., failed: NAMES)`, a `CRASH PACKAGE` for a
package that ended the process or was stopped, `BATCH` where a batch of
about 240 s stops, and a final `SUMMARY total ... pass ... fail ... crash
... timeout 0 skip ... (batch K)`. Batch 1 also prints, on its first round, a `SKIP
PACKAGE: REASON` for each package left out
(`userland/nonos_go/std/skips.txt`).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`, the set of `SANDBOX_CAPS` and Debug the
kernel spawns it with (`src/userspace/tool_capsules/compiled_tests.rs`):

- `0x01` CoreExec, `0x10` Memory: run, the heap and the threads of the Go
  runtime.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the directory of
  each package and the place of the runner under `/tmp`.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: the packages whose tests need either are
left out, and a test that would start the test binary again or the go
tool skips (`userland/nonos_go/std/testenv`).

Endpoints: service `service:5266:tool.go-std`, reply
`reply:5267:endpoint.tool.go-std.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `go-std` (from the
first package), `go-std N` (from package N) or `go-std resume` (from
`/tmp/go-std.at`), with its records on the Terminal and, with Debug, on
serial.

## State and privacy

`/tmp/go-std` holds the directory of the package that runs,
`/tmp/go-std.out` the output of its tests, `/tmp/go-std.at` the place and
counts of the run, and `/tmp/go-std.done` marks a finished run in this
boot; all live in `/tmp` and go with the boot. It holds no device,
graphics or key authority.

## Build and test

- `make target/upstream-go-std/bin/go-std GO_STD_BATCH=K`, or the Nix
  build of a development image with `nonos-capsule-go-std`
  (`upstream.go-std` in `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_go/std/check.sh` holds the runner
  to its fixture and `userland/nonos_go/std/host.sh` writes the Linux
  reference, `userland/nonos_go/test/go-std.expected`.
- On NONOS: `tools/nonos-drive --steps userland/nonos_go/test/go-std.steps`
  for one batch, setup then rounds of `go-std resume`; for several, the
  steps `python3 -m nonos_go_std steps userland/nonos_go/test/go-std.steps
  userland/nonos_go/std/batches.txt 5-10` writes (run from `tools`), each
  batch in turn until its `(batch K)` summary
  ([`tools/nonos_go_std/steps.py:43`](../../tools/nonos_go_std/steps.py#L43 "steps")). `python3 -m nonos_libc_compare LINUX_LOG
  SERIAL_LOGS --suite go`, with the serial logs of every batch joined,
  holds the NONOS verdicts against the Linux ones by package.

## Not done yet

- No booted run of `go-std` yet. The partial run of
  [row O-R4](../../docs/release/0.9.4/os-apps.md#runtimes-and-compilers),
  batches 1 to 3 of 22, is of the other suite,
  [`capsule_go_tests`](../capsule_go_tests/README.md), which runs each test
  binary as a child and has the network: its packages include `net/http`,
  which `go-std` leaves out.
- The aarch64 program is built and checked as a file, not run.
- The Nix derivation is written but not built here.
