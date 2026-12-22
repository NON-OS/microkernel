# capsule_lua_test

The official Lua test suite on a booted NONOS, on Lua built for the NONOS C
library: `lua-test`, the Lua 5.5.1 interpreter with the files of
`lua-5.5.1-tests` carried inside, built by `userland/nonos_lua/build.sh` and
run by `userland/nonos_lua/suite/runner.c`. This directory holds the capsule
declaration; the build, the runner and their checks are `userland/nonos_lua`.
It exists to show what the upstream Lua suite does on a booted NONOS.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-lua-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the suite under `/tmp/lua-test` and runs one file of the
suite a case, in the order of `all.lua` and as `all.lua` runs it in the
portable mode the suite documents (`_U=true`), each in a new Lua state. It
prints records in the shape of the libc-test runner: `RUN N NAME`, then
`PASS NAME` or `FAIL NAME (WHY)`, `SKIP NAME: WHY` for the two files that
mode does not run, a `CRASH NAME` for a file that ended the process or was
stopped, `BATCH` where a batch of about 240 s stops, and a final `SUMMARY
total 30 pass ... fail ... crash ... timeout 0 skip 2`. What the files
print goes to the Terminal between the records.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the suite and the
  runner place under `/tmp` and the files the suite makes.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn.

Endpoints: service `service:5244:tool.lua-test`, reply
`reply:5245:endpoint.tool.lua-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `lua-test` (from the
first case), `lua-test N` (from case N) or `lua-test resume` (from
`/tmp/lua-test.at`), with its output on the Terminal and, with Debug, on
serial.

## State and privacy

`/tmp/lua-test` holds the suite files, `/tmp/lua-test.at` the place and
counts of the run, and `/tmp/lua-test.done` marks a finished run in this
boot; all live in `/tmp` and go with the boot. The files the suite makes
are its own. The Terminal starts it with no environment, and it sets PATH
to `/capsules` for the suite, which asks for one
(`userland/nonos_lua/suite/shell_path.h`). It holds no device, graphics or
key authority.

## Build and test

- `make target/upstream-lua-test/bin/lua-test`, or the Nix build of a
  development image with `nonos-capsule-lua-test` (`upstream.lua-test` in
  `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_lua/test/run.sh` checks the
  program, the runner, and the suite on Linux, plain and under the call
  probe. At this release the Linux reference gives `SUMMARY total 30 pass 27
  fail 1 crash 0 timeout 0 skip 2`; the failure is `literals.lua`, which
  fails on musl (`userland/nonos_lua/README.md`).
- On NONOS, `tools/nonos-drive --steps userland/nonos_lua/test/lua-test.steps`:
  setup, then 4 rounds of `lua-test resume`. `python3 -m nonos_libc_compare
  LINUX_LOG SERIAL_LOG --suite lua` holds the NONOS verdicts against the
  Linux ones by name.

## Not done yet

- No row gates a booted run. Run 033 (commit `07937d836f`, image sha256 `afb6abe7c2a8748ef82e16e7c8873b45749eea4c7c499ba512195501eea1834d`, KVM with 8 CPUs and 8 GB, serial log sha256 `f79eaad2588e1bd634fd65eb351022260f9060df88ed1209c4b9810a396f7a13`)
  gives total 30, pass 27, fail 1, skip 2, the same as Linux: `literals.lua:300` fails there the same way, and `main.lua` and `big.lua` are skipped in portable mode.
  The run of 2026-12-15 is in [runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results).
- The aarch64 program is built and checked as a file; it was not run.
- The call probe on the build machine predicts the Linux result for NONOS
  with no call left without a case and three refusals met on the way
  (`userland/nonos_lua/README.md`). It proves nothing about a booted run.
