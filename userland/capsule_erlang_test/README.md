# capsule_erlang_test

Chosen test cases of the OTP test suites on a booted NONOS:
`erlang-test`, the BEAM emulator of the pinned Erlang/OTP release
(`userland/nonos_erlang`), built for the NONOS C library with no JIT, with
kernel, stdlib, compiler, the boot file, 2244 cases of `lib/stdlib/test`
and `erts/emulator/test` and its runner carried inside, built by
`userland/nonos_erlang/suite/build.sh` and run by
`userland/nonos_erlang/suite/erlang_test.erl`. This directory holds the
capsule declaration; the build, the runner and their checks are in
`userland/nonos_erlang`. This page is for someone building a development
image with the capsule or reading what it prints.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-erlang-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The runner writes the carried files under `/tmp/erlang-test` and runs one
case at a time, in the order of `userland/nonos_erlang/suite/cases.txt`,
as test_server of common_test runs a case: its init and end functions
around it, in a process of its own whose output goes nowhere. The records
go to the Terminal: `RUN N NAME`, then `PASS NAME`, `FAIL NAME (WHY)`,
`TIMEOUT NAME (WHY)` for a case past 180 s or `SKIP NAME: WHY`, a `CRASH
NAME` for a case that ended the emulator or was stopped, `BATCH` where a
batch of about 240 s stops, and a final `SUMMARY total 4250 pass ... fail
... crash ... timeout ... skip ...`. The 2006 cases the list leaves out
are skips with their reason (`userland/nonos_erlang/test/README.md`).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run, the heap, and the threads of the
  schedulers.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the carried files,
  the private directory of each case and the runner place under `/tmp`.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: no distribution and no epmd, and
`open_port` of a program and `os:cmd` are refused with ENOSYS
(`userland/nonos_erlang/calls.md`); the cases that need them are skips.

Endpoints: service `service:5256:tool.erlang-test`, reply
`reply:5257:endpoint.tool.erlang-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `erlang-test` (from
the first case), `erlang-test N` (from case N) or `erlang-test resume`
(from `/tmp/erlang-test.at`), with its records on the Terminal and, with
Debug, on serial.

## State and privacy

`/tmp/erlang-test` holds the carried files and the private directories of
the cases, `/tmp/erlang-test.at` the place and counts of the run, and
`/tmp/erlang-test.done` marks a finished run in this boot; all live in
`/tmp` and go with the boot. It holds no device, graphics or key
authority.

## Build and test

- `make target/upstream-erlang-test/bin/erlang-test`, or the Nix build of
  a development image with `nonos-capsule-erlang-test`
  (`upstream.erlang-test` in `tools/nix/capsules.nix`, its recipe in
  `tools/nix/beam-test.nix`).
- On the build machine: `userland/nonos_erlang/test/run.sh` checks the
  programs, the refusals and the suite, `userland/nonos_erlang/suite/check.sh`
  the runner, and `userland/nonos_erlang/suite/host.sh` writes the Linux
  reference, `userland/nonos_erlang/test/erlang-test.expected`:
  `SUMMARY total 4250 pass 2197 fail 37 crash 0 timeout 0 skip 2016`.
- On NONOS, `tools/nonos-drive --steps userland/nonos_erlang/test/erlang-test.steps`:
  setup, then 16 rounds of `erlang-test resume`. `python3 -m
  nonos_libc_compare LINUX_LOG SERIAL_LOG --suite erlang` holds the NONOS
  verdicts against the Linux ones by name.

## Not done yet

- Booted on 2026-12-15: total 4250, pass 2178, fail 57, skip 2015,
  against pass 2197, fail 37, skip 2016 on Linux
  ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- Booted again on 2026-12-21, commit `5a0233214c`, image sha256
  `7edb54fa241cab77db6335e488abc9dfa7e7793ae3e5203832246dffef867708`,
  KVM, 8 cores, 8 GB, serial log sha256
  `cb165f79bce8748134ecb0af09f9820ae685be38682f7e7962a206d0cf57524c`:
  pass 2195 of 4250, against 2197 on Linux. Both pass 2187; 10 pass on
  Linux alone, 8 on NONOS alone, and every case was reached.
- Of those 10, seven need a symbolic link: `filelib_SUITE`
  `ensure_dir_symlink`, `ensure_path_symlink`, `file_props_symlink`,
  `is_file_symlink`, `safe_relative_path_links` and `wildcard_symlink`,
  and `tar_SUITE` `symlinks`. The file store holds no links: the C
  library refuses `symlink` and `link` with EPERM
  ([`mapping.md`](../nonos_musl/docs/mapping.md)) and answers `readlink`
  of a path that exists with EINVAL, as for one that is not a link
  ([`userland/nonos_musl/overlay/src/nonos/fd.c:2006`](../nonos_musl/overlay/src/nonos/fd.c#L2006 "SYS_readlinkat")),
  a stated refusal. `filename_SUITE` `t_basedir_xdg` builds paths from
  `HOME`, which the NONOS shell does not export; on Linux with `HOME`
  unset it fails the same way. The runner now sets `HOME` to the
  `-home` of the emulator when it is unset
  ([`erlang_test_home.erl:13`](../nonos_erlang/suite/erlang_test_home.erl#L13 "fill")),
  not yet booted. The other two, `ets_SUITE` `test_throughput_benchmark`
  and `file_sorter_SUITE` `badarg` (`enoent` where Linux gives `badarg`),
  have no known cause yet.
- The aarch64 program is built and checked as a file, not run.
- The Nix derivation is written but not built here.
