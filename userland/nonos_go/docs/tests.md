# nonos_go: tests, known gaps and figures

This page covers how the port is tested, the gaps known today, and the measured figures.

## Test

`userland/nonos_go/test-std.sh [K...]` runs the tests of the standard library on
NONOS: per batch, a development image whose `go_tests` capsule
(`userland/capsule_go_tests`) runs the batch test binaries under QEMU, then
`gotests.py report` over the serial log of every batch, written to
`target/go-tests/`. `userland/capsule_go_proof` is the smaller check: one
native Go program that prints a `GO-PROOF PASS` or `GO-PROOF FAIL` line per
check.

`userland/nonos_go/test/probe.sh NONOS_GO_OUT TOOLS WORK` runs the tools of
`build-tools.sh` for `nonos/amd64` on an x86_64 Linux host, under
`tools/nonos_go_probe`: every SYSCALL instruction of every thread stops
under ptrace and is answered from `abi/syscalls.toml`, by the host for
memory, futexes and threads and by the probe for the clocks, the arguments,
child processes and the file service, over a directory that stands for the
store. It runs the tests of the rooted start in `syscall` (patch 0024) and
of file and socket calls from a `testing/synctest` bubble (patch 0026), then
the go tool as go-test rooted at a run `/tmp/go/1.1` that holds the sources
`hello` reads: `go version`, `go env` from a hostile environment the runner
replaces, a build whose `go.env` names a CC and a GOCACHEPROG, EPERM with no
program started, nine starts it refuses with their errnos (one a run of the
whole GOROOT, over 2048 names), `compile.elf` and `link.elf` refusing
`GOARCH=riscv64` (patch 0023), `go build` of `test/hello` with no `link`
image packed, ENOENT at its named start, and with the whole pack, each tool
started by name, then the program it wrote, rooted at `child/run.0`. It fails when the output is not [`test/go-build.expected`](../test/go-build.expected), or
when a call, file operation or service the probe has no answer for was asked.

`python3 -m unittest discover -s userland/nonos_go/test -p 'test_*.py'` holds
what a steps file types at the console to the rule of the runner, read from
patch 0024: `build` and `list` carry `-mod=readonly` or `-mod=vendor`, or the
runner refuses the run with EINVAL and exit code 22
([`test/test_steps.py:72`](../test/test_steps.py#L72 "reads_it_only")). It
holds the booted row to no fixed wait over a minute: the row waits for the
last line of the run, `hello: ok`, and goes on as soon as it comes
([`test/test_steps.py:79`](../test/test_steps.py#L79 "the_row_waits")).

The probe is not the kernel, and a run predicts a booted run and is not
one. It checks no signature and reads no manifest. It starts its first
program whatever its size, and notes one over the kernel bound. It starts
a child in one step, so it never refuses a spawn for the bytes in flight. Its store
counts a file by its length where the service counts what it allocated.

## Known gaps

- Signals: NONOS delivers no signal to a native program, so the runtime
  installs no signal handler. There is no SIGPROF, so a `runtime/pprof` CPU
  profile holds no samples, and `os/signal` delivers nothing; its tests are
  built for `unix` alone, and none run on nonos. Both need signal delivery
  in the kernel.
- `go build` on a booted NONOS: `compile.elf` is over the 16 MiB an image
  may be to be started, and no seal puts the tools
  in a store with the three signed files each needs. No development image
  carries them, so there is no booted run and no steps file for one.
- A program `go build` wrote cannot be started from Go: the port has no
  local form of `MkProcSpawn`, so `go run` and `go test` build and then
  fail to start.
- A spawn refused ENOMEM eight times in a row fails ENOMEM: the kernel
  refuses one when the spawns in flight would hold more than two calls at
  their bound, or when its heap is at the floor, and the port asks again
  with pauses of 1 to 64 ms (patch 0025).
- The writes of the runtime itself (a panic, `print`) are not waited out
  on a full output, as `syscall.Write` waits since patch 0025: answered
  EAGAIN, they end with what went before.

## Figures

On a 4-core cloud container, host Go 1.24.7, at b46ed37e2b:

| What | Command | Result |
|---|---|---|
| toolchain build, both targets' std | `userland/nonos_go/build.sh $OUT` | 215 s |
| toolchain size | `du -sh $OUT/go` | 283 MB, and 399 MB of build cache |
| hello world, `fmt.Println`, warm cache | `GOOS=nonos GOARCH=amd64 $OUT/go/bin/go build` | 0.22 s, 2 461 027 bytes, static PIE |
| the same for arm64 | `GOOS=nonos GOARCH=arm64 ...` | 0.23 s, 2 426 929 bytes, static PIE |

The standard library test totals come from `test-std.sh`, which boots one
image per batch, and are not taken on that container.

On a container of the same class, host Go 1.24.7, with patches 0001 to
0023, under the probe and on no booted kernel:

| What | Command | Result |
|---|---|---|
| the Go tools | `userland/nonos_go/build-tools.sh $OUT` | eight images, each passes the check; sizes in the table above |
| `go version`, `go build`, the program | `userland/nonos_go/test/probe.sh $OUT $OUT/tools $WORK` | the seven expected lines, nothing unanswered; the runner refuses `go run`, `-toolexec`, the external linker, a response file, an `@` argument, `go env` with no key, an unrooted start (EPERM), a run over 2048 names (E2BIG) and `-mod=mod` (EINVAL); a program `go.env` names is never started (EPERM); with no `link` image packed the build ends ENOENT at its named start; with the pack it starts compile, asm and link by name, each on a `[TOOL-START]` note with `image=<name>`, and writes `hello.elf` |
| the same build with an empty cache | `PROBE_COLD=1 userland/nonos_go/test/probe.sh $OUT $OUT/tools $WORK` | the probed tools build the 59 standard library packages too: nothing unanswered, and a `hello.elf` equal byte for byte to the one above. One process made at most 572 names of the 2048 it may, the store reached 4677 names of 8192, 63.8 MB of the 160 MiB in client files. The open handles stay far under the 1024 bound, between 15 and 20 in the runs so far: with `-p 2` that count follows the order of the parallel build and changes from run to run |
| `syscall` Flock and UtimesNano tests, `os` rename and file time tests with TestRootChtimes | each test binary under `tools/nonos_go_probe` | 6 of 6 and 11 of 11 pass |
