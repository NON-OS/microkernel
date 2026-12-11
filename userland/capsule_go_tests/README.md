# capsule_go_tests

The runner for the tests of the Go standard library on NONOS: a native Go
program built for `GOOS=nonos` by the toolchain of the port from `src/`. It reads
`/go_tests/index` from the store, and for each package listed unpacks the
the directory of the package from `/go_tests/<name>.zip` into `/tmp/gotest/<name>`
and runs its test binary, `/capsules/go_tests/<name>.elf`, as its own child
with `-test.v -test.short`, the way `go test` does. Every result is one
line on the console:

```text
GOTEST-START <pkg>
GOTEST <pkg> PASS|FAIL|SKIP <test> [<reason>]
GOTEST-OUT <pkg> <a line of a failing test output>
GOTEST-END <pkg> ok|FAIL|timeout|crash exit=<code> secs=<n>
GOTEST-DONE packages=<n>
```

`userland/nonos_go/gotests.py report` turns the serial logs into totals, a
verdict per package and every skip with its reason.

The runner reads a test binary standard output and standard error on one
pipe, so the stack of a panic reaches a crash `GOTEST-OUT` lines, and reads it
to its end whatever its lines' length: a line past 64 KiB is cut, never the
reading, so the PASS of the binary or FAIL at the end is always seen. Each
binary runs with `ZONEINFO=/go_tests/zoneinfo.zip`, the port toolchain
time zone database, which the seal puts in the store beside the batch.

- `CAPSULE_REQUIRED_CAPS = 0x10000000005D`: CoreExec, Network, IPC, Memory
  and FileSystem, and ProcessSpawn (`1 << 44`) to start the test binaries.
  All are required: a child is started with the required set of its manifest, and
  the manifest of every test binary asks for the same. Debug (`0x100`) is
  optional, for the serial copy of the output. It requests no hardware or
  raw storage authority.
- Service `service:4544:go_tests`, reply `reply:4545:endpoint.go_tests.reply`,
  and three instance pairs (4546 to 4551) for the test binaries and for
  tests that start their own binary again.
- Development only (`CAPSULE_DEV_ONLY`), turned on by the
  `nonos-capsule-go-tests` feature. The test binaries are not part of the
  capsule: the development seal (`tools/nonos_seal/go_tests.py`) signs each
  under the identity of this capsule, with its own manifest, when `nonos.toml`
  sets `[store] go_tests = "K/N"`, and puts batch K in the store. A release
  seal refuses the setting.
- `userland/nonos_go/test-std.sh` builds and boots one development image per
  batch under QEMU and writes the report to `target/go-tests/`.
- A test binary over the 16 MiB spawn limit of the kernel is linked again without
  DWARF; one still over it is not run and is listed in the report with its
  size.
- The program calls the kernel through the Mk syscalls (nonos-sys-v1) from
  the Go runtime and `syscall` package; its children are started with
  MkProcSpawn.
