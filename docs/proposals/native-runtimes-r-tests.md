# R1: tests, reverts and registration

Part of the [native runtimes plan](native-runtimes-plan.md); the files and
recipe of R1 are on [the R1 page](native-runtimes-r-unit.md). This page
says what R1 runs, what it must catch and where the capsule is named. It
is for the person who builds R1 and the reviewer who checks its gate.

## The suite

The 49 test files of R 4.6.2, their compare rules, the 14 skip lines and
the way `r-test` runs one file a process, and the files left out because
they start a program, are on [the runner page](native-runtimes-r-runner.md).

## The Linux reference

`suite/host.sh` builds the same runner against the host R of the recipe
(the C compiler of the development shell over its glibc) and runs it to
the `SUMMARY`. A run line is one that passes there; anything else is a
skip line with its reason, as `userland/nonos_perl/suite/cases.txt` keeps
only files that pass on the build machine. The measured reference, in
`test/r-test.expected`, is `SUMMARY total 63 pass 43 fail 0 crash 0
timeout 0 skip 20`: the 14 left out, the five that start a program and
`reg-plot-latin1.R`, which ends with status 1 on Linux. The steps file
takes the wait of each round from the seconds the reference measured for
its file.

## Host tests

| Command | What it holds |
|---|---|
| `python3 -m unittest discover -s tools/nonos_r -t tools` | pins (a changed sha256 is refused), the unpack (a link and a member outside the top directory are refused), `select.py` (an unknown line and a missing file are refused), `pack.py` (the format of `tools/nonos_ruby/pack.py`), `starts.py` (a start not allowed and a fork that runs no program are found), and the reverts of these and of the seal pair (`test_reverts.py`) |
| `python3 -m unittest tools.nonos_libc_compare.test_r` | the records of `r-test` parsed, a CRASH on resume counted, the rounds of the `r` suite |
| `nonos_r/suite/check.sh` (userland) | the runner on `fixture/`, linked with the objects of NONOS over the stock musl with every start refused: a pass, a FAIL with the first differing line, a difference under `RVAL_IF_DIFF=0` as a note, an R error (status 1), a skip line, `q()` in the middle of a file (its own verdict, the next file run), a shared object not linked refused and a linked package found, a case that ends the process (CRASH on resume), an R2 line, the start past the end refused |
| `nonos_r/test/run.sh` (userland) | the native check of `R` and `r-test`, the call probe (no refusal but the clone of `posix_spawn` of the stock musl), `test/port.sh`, the Linux reference and its trace of process starts |
| `nonos_r/test/port.sh` (userland) | R linked with the stock musl and `test/refuse.c` (every start refused): `utils` and `stats` load, `system`, `system(intern = TRUE)` with and without a timeout, and `pipe()` give status 127 with no R error, the temporary directory is gone; the same link with `sysutils.c`, `platform.c` and `sys-unix.c` of the release must fail |
| `python3 tools/nonos_libcxx_tests/test_driver_syntax.py` | `nonos-cc` with the flang objects and archives of R |
| `python3 -m unittest tools.nonos_dev_image_tests.test_store_r_test` | the pack is in an image whose kernel names r-test, in no other, and a release seal that names it is refused |

## Reverts

Each check above is held by taking its code back out.
`tools/nonos_r/test_reverts.py`, run by the static lane, changes the code
of a module in a fresh interpreter and needs its test to fail: the sha256
check of `source.py` removed, the member check and the link check of the
unpack removed, the refusal of an unknown line and of a missing file in
`select.py` removed, the two refusals of `starts.py` removed (the
process-start check of `run.sh`), and the r-test pair taken out of the
seal loop (`test_store_r_test.py` must fail).
`userland/nonos_r/test/reverts.sh`, which needs the built R, does the same
on a scratch copy of `userland/nonos_r`: the name match of `dynload.c`
replaced by an always-found entry (`check.sh` must fail on the fixture
that loads an unknown shared object), the `.Rout.save` compare replaced by
status only (the fixture with a changed line), the cleanup hook of `end.c`
removed (every case then loses its verdict), and the 16 MiB check of
`suite/build.sh` removed (a bound of 1000 bytes must refuse the link, and
without the check the link passes). `test/port.sh` holds the port the same
way: R with the files of the release in place of the ported ones must
fail it. No reverts entry of `userland/nonos_musl/test/fake` is needed, as
R1 does not change the C library.

## The capsule

`capsule_r_test/Capsule.mk` of `userland`, as
`userland/capsule_haskell_test/Capsule.mk`: `CAPSULE_DEV_ONLY := 1`,
slug and handle `r-test`, `service:5274:tool.r-test` and
`reply:5275:endpoint.tool.r-test.reply`, free on main
(`scripts/check_capsule_ports.py` is run again before the commit), required
capabilities `0x59` (CoreExec, IPC, Memory, FileSystem: the runner writes
under `/tmp`; no network), optional `0x100` (Debug, for the serial
console), ceiling `0x159`, feature `nonos-capsule-r-test`, IPC peer
`vfs_pool`.

## Where the capsule is named

The places the haskell-test capsule names, read from its commit: the
feature in `Cargo.toml`; the include in `mk/20-build.mk`;
`nonos-ci/arch-reach/capsules.txt`; `nonos_r` in the loop of tool suites
of `nonos-ci/run-static-checks.sh`, so the tests of `tools/nonos_r` run in
the static lane; `scripts/cap_audit_kernel.py`,
`scripts/cap_audit_selftest.py` and `scripts/check_prebuilt_embeds.py`;
`DEV_APPS` of `src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs`;
`src/services/registry/system_names.txt`;
`src/userspace/tool_capsules/compiled_tests.rs`, `dev_tools.rs`, and the
cfg lists of `mod.rs` and `spec.rs`; `tools/nix/capsules.json`,
`capsules.nix`, `checks.nix`, the assert of `config.nix` and `inputs.json`
(`python3 tools/nix/inputs.py`); `tools/nonos_dev_image_tests/test_nix_offline.py`;
the `r` entry of `tools/nonos_libc_compare/suites.py`, `__main__.py`,
`parse.py` and `rounds.py`; the Terminal help and tool lists
(`userland/capsule_terminal/src/command/builtin/help_usage/tools.rs`,
`builtin/tool.rs`, `userland/terminal_line_proofs/src/help/tool_tests/lists.rs`);
`userland/kernel_proofs/src/dev_serial/registry.rs` and `world.rs`;
`userland/spawn_bound_proofs/src/tests/tool_dev_serial.rs`;
`docs/userland/sdk/c-and-cpp.md`, `docs/reference/capsules-n-r.md` and
`docs/reference/shell.md` (`python3 tools/doc_ref/doc_ref.py`). The store
pack adds what java-test added: `mk/60-nix.mk`, `tools/nix/store.json`,
`tools/nonos_preflight/store_groups.py`, a case in
`scripts/dev_scope_selftest.py` and `test_store_r_test.py` in
`tools/nonos_dev_image_tests`.

## The seal: a trust-path change

The seal is trust path. R1 changes it in one place: `R_TEST_FEATURE,
R_TEST_GROUP = "nonos-capsule-r-test", "r_test"` beside the java-test
pair, and that pair added to the loop that already refuses a development
feature in a release
([`tools/nonos_seal/store.py:67-73`](../../tools/nonos_seal/store.py#L67-L73 "a release seal refuses it")).
The rule kept, fail closed: the `r_test` group is packed only when the
kernel names `nonos-capsule-r-test`, and a seal that is not a development
seal and names it stops with the message of that loop. Nothing else of
the seal, its keys or its checks changes. This section is the design;
R1 lands only after its review.

## Gate and the booted run

`NONOS_IN_FLAKE=1 bash nonos-ci/local-checks.sh origin/main` ends with
`local-checks: pass`. The booted run is a guest job: a development
image with `nonos-capsule-r-test`, `tools/nonos-drive` with
`nonos_r/test/r-test.steps` of `userland`, then `python3 -m nonos_libc_compare
LINUX_LOG SERIAL_LOG --suite r`; until that run every NONOS outcome of R1
is a prediction.
