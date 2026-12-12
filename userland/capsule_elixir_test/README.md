# capsule_elixir_test

The ExUnit tests of Elixir on a booted NONOS: `elixir-test`, the BEAM
emulator of the pinned Erlang/OTP release (`userland/nonos_erlang`),
built for the NONOS C library with no JIT, with kernel, stdlib, compiler,
the elixir, eex, ex_unit and logger applications of the pinned Elixir
release, the 116 test files of `lib/elixir/test/elixir` the list runs
(of its 117, `kernel/cli_test.exs` is skipped and not carried) and its
runner carried inside, built by `userland/nonos_elixir/suite/build.sh`
and run by `userland/nonos_elixir/suite/elixir_test.ex`. This directory holds the
capsule declaration; the build, the runner and their checks are in
`userland/nonos_elixir`. This page is for someone building a development
image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-elixir-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the carried files under `/tmp/elixir-test` and runs one
test file at a time, in the order of `userland/nonos_elixir/suite/files.txt`,
in a process of its own whose output goes nowhere. The records go to the
Terminal, one per file: `PASS FILE (...)`, `FAIL FILE (...)`, `TIMEOUT
FILE`, `SKIP FILE: WHY`, `CRASH FILE`, `BATCH` where a batch of about
240 s stops, and a final `SUMMARY total 117 pass ... fail ... crash ...
timeout ... skip ...` (`userland/nonos_elixir/README.md`).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, the heap, and the threads of the
  schedulers.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the carried files,
  the files the tests make and the runner place under `/tmp`.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: no distribution and no epmd, and
`open_port` of a program and `os:cmd` are refused with ENOSYS
(`userland/nonos_erlang/calls.md`); the tests that need them are left
out by `suite/files.txt`.

Endpoints: service `service:5268:tool.elixir-test`, reply
`reply:5269:endpoint.tool.elixir-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `elixir-test` (from
the first file), `elixir-test N` (from file N) or `elixir-test resume`
(from `/tmp/elixir-test.at`), with its records on the Terminal and, with
Debug, on serial.

## State and privacy

`/tmp/elixir-test` holds the carried files and the files the tests make,
`/tmp/elixir-test.at` the place and counts of the run, and
`/tmp/elixir-test.done` marks a finished run in this boot; all live in
`/tmp` and go with the boot. It holds no device, graphics or key
authority.

## Build and test

- `make target/upstream-elixir-test/bin/elixir-test`, or the Nix build of
  a development image with `nonos-capsule-elixir-test`
  (`elixir-test` in `tools/nix/beam-test.nix`).
- On the build machine: `userland/nonos_elixir/suite/check.sh` checks the
  runner, and `userland/nonos_elixir/suite/host.sh` writes the Linux
  reference, `userland/nonos_elixir/test/elixir-test.expected`:
  `SUMMARY total 117 pass 108 fail 8 crash 0 timeout 0 skip 1`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_elixir/test/elixir-test.steps`:
  setup, then 12 rounds of `elixir-test resume`. `python3 -m
  nonos_libc_compare LINUX_LOG SERIAL_LOG --suite elixir` holds the NONOS
  verdicts against the Linux ones by file.

## Not done yet

- No booted run yet.
- The aarch64 program is not built here.
- The Nix derivation is written but not built here.
