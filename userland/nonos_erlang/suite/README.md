# nonos_erlang suite: the erlang-test program

`erlang-test` is the NONOS BEAM emulator of `../build.sh` with a runner
of its own and every file a run reads carried inside. This page is for
someone changing the runner or reading what it does with a case.

## What it carries

`stage.sh` lays out the files and `tools/nonos_erlang/pack.py` packs them
in the pack of ruby-test (`tools/nonos_ruby/pack.py`): the boot file
`bin/start_clean.boot`, the `ebin` and `include` directories of kernel,
stdlib and compiler, the runner modules of this directory in `suite/`,
the compiled test modules of `lib/stdlib/test` and `erts/emulator/test`
in `test/` with the data directory of each suite that has a case to run,
`cases.txt` and `inetrc`. Every beam file is stripped of its debug
information and documentation (`beam_lib:strip_files`). `pack.c` puts the
pack in the program, `runner.c` writes it out under
`$ERLANG_TEST_ROOT/erlang-test` (default `/tmp/erlang-test`) with
`unpack.h` of `userland/nonos_ruby/suite` and starts the emulator there,
and `erlang-test.mk` links the two with the objects of the emulator, its
`erl_main.o` left out. The program must stay under the 16 MiB the kernel
loads; `build.sh` refuses it otherwise.

## How a case runs

`runner.c` starts the emulator as `erlexec` would, with `-Bd` (Ctrl-C ends
it), a literal area of 64 MiB (`../calls.md` says why), no spinning
schedulers, `-noshell -noinput`, the `inetrc` that resolves host names
from files alone, and `-run erlang_test main` with its own arguments:
nothing, `N` or `resume`.

`erlang_test.erl` reads `cases.txt` and runs the cases in its order. A
`skip` line is a `SKIP` record. A `run` line runs in
`erlang_test_case.erl` as test_server of common_test runs a case:
`init_per_suite`, `init_per_group` of each group on the way,
`init_per_testcase`, the case, and the end functions in the reverse
order, in one process of its own whose group leader is a sink
(`erlang_test_sink.erl`), so what a case prints is not among the records:
it goes to `output.log` of the work directory, as does what logger reports
(`erlang_test_out.erl`), and the console carries the records alone.
The config holds `data_dir`, `priv_dir` (a fresh directory of its own)
and, inside a group, its properties. `erlang_test_verdict.erl` gives the
verdict as test_server gives it. A case still running after 180 s is
stopped, a `TIMEOUT`. The working directory a case changes is put back
after it. `ct.erl`, `ct_event.erl` and `test_server.erl` give the
functions of `tools/nonos_erlang/given.py` and no other: a case that
calls another one is a skip of the list.

The records, one a line on the standard output: `RUN N NAME`, then `PASS
NAME`, `FAIL NAME (WHY)`, `TIMEOUT NAME (WHY)` or `SKIP NAME: WHY`; `CRASH
NAME (...)` on a resume, for a case that ended the emulator or was
stopped; `BATCH stops before N NAME: run erlang-test resume` once a batch
has run 240 s (`ERLANG_TEST_BATCH` changes it); and a final `SUMMARY total
T pass P fail F crash C timeout X skip S`. The place of a run, its next
case and counts, is kept in `$ERLANG_TEST_ROOT/erlang-test.at`
(`erlang_test_place.erl`), written before each case, and a finished run
leaves `erlang-test.done`; `erlang-test resume` after it prints that the
summary is complete. The NONOS shell exports no `HOME`, so the runner
sets it to the `-home` of the emulator when it is unset
(`erlang_test_home.erl`), as a Linux login would have it.

## Checks

- `check.sh`: the runner on the Erlang of `../host.sh`, held to
  `fixture/records.expected` over the cases of `fixture/fixture_SUITE.erl`:
  each verdict, a group, the data and private directories, a case that
  moves the working directory, one that prints, one that ends the
  emulator and the CRASH a resume records for it, one that reads `HOME`
  in an emulator started without it, a start from N, a start past the
  last case and a batch.
- `host.sh`: the Linux reference, `../test/erlang-test.expected`.
