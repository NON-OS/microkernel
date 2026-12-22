# go-std: the tests of the Go standard library, one program a batch

`go test std` on a booted NONOS, native: the tests of each package of the
standard library of the pinned Go (1.27.4, `userland/nonos_go`) that needs
no network and no process spawn, compiled ahead on the build machine for
`GOOS=nonos` and linked, a batch of packages at a time, into one program,
`go-std`, carried by the development capsule `userland/capsule_go_std`.
The same batches built for `linux/amd64` give the Linux reference,
`userland/nonos_go/test/go-std.expected`.

## Native

`go-std` is a Go program of the port and nothing else: no C library, no
Linux personality. The runtime of the port reaches the kernel through its
own trap entries, seven on x86_64 and six on aarch64 (`../test/traps-*.txt`);
`build.sh` runs `tools/nonos-native-check program ARCH go-std --traps` on
every program it builds and refuses one that traps anywhere else. Every
test binary of a batch is in that one program, so the check holds for all
of them.

Preemption: NONOS delivers no signals, so the port sets
`preemptMSupported = false` (patch 0002): goroutines are preempted at
calls only, never by a signal, and the runtime asks the kernel for no
signal. The Linux reference runs with `GODEBUG=asyncpreemptoff=1` so both
sides schedule the same way. No kernel change and no new kernel op is
needed for these tests.

## How one program holds many test packages

`gen` (run by `build.sh`) writes a `go build -overlay` of the source tree:

- an internal test file `x_test.go` of package P becomes a file of P that
  keeps the GOOS and GOARCH constraint of its name (`gen/names.go`);
- the external tests of P become package `P/nonosx`;
- a list of the Test, Fuzz and Example functions and TestMain of each
  package goes to a link package (`nonosstdlink`, or `T/nonosstdlink` for
  a package internal to tree T), of type `internal/gostdlist.Pkg`;
- the main, `testing/nonosstd`, is `runner/` and imports the links;
- `pack.zip`, embedded in the program, holds each package directory, its
  testdata and the files outside it its tests name (`gen/refs.go`).

The runner unpacks a package into `/tmp/go-std`, enters it and runs it
through `testing.MainStart` as `go test -short -v -timeout 10m` would,
its own TestMain included; an `os.Exit` of a test ends that package alone.
The output of the tests goes to a file, and a `FAIL` record is followed
by the last 20 lines of each failed test, each line after `  | `, so a
booted serial log says why (`runner/output.go`).
`testenv/zz_nonosstd.go` makes `testenv` answer that exec and go build are
missing, so tests that need either skip, on NONOS and Linux alike.
`drop.txt` lists the few tests that hold a fact one program changes.

## Packages

`plan.sh` lists the 259 packages with tests and chooses (`python3 -m
nonos_go_std select`, `tools/nonos_go_std`): 27 need the network, 25 start
a process, 13 are left out by `fits.sh` or by hand (`left_out.txt`, each
with its reason: tests that read the GOROOT source tree, embed files of
another directory, form an import cycle with the program, or read files as
the program starts). The other 194 go into 10 batches (`batches.txt`), each
program under 16 MiB; the 65 left out are `skips.txt`, printed as `SKIP`
records by batch 1.

## Commands

- `plan.sh NONOS_GO_OUT WORK`: `batches.txt` and `skips.txt`.
- `build.sh NONOS_GO_OUT OUT K [x86_64|aarch64|linux]`: the program of
  batch K, native-checked for the NONOS targets.
- `host.sh NONOS_GO_OUT WORK`: the Linux reference, every batch.
- `check.sh NONOS_GO_OUT WORK`: the generator to its tests, the runner
  to its fixture (`check/records.expected`) and the failed tails to
  `runner/output_test.go`.
- `fits.sh NONOS_GO_OUT OUT PKG...`: why a package does not build in.

NONOS_GO_OUT is the output of `userland/nonos_go/build.sh`.

## On NONOS

One development image per batch (`[store] go_std = K`,
`nonos-capsule-go-std`), driven by
`tools/nonos-drive --steps userland/nonos_go/test/go-std.steps`, then
`python3 -m nonos_libc_compare go-std.expected SERIAL... --suite go`.
No booted run yet: the NONOS column is open.
