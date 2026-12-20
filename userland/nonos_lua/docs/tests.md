# nonos_lua: the suite runner and tests

This page covers the runner of the official test suite, the tests run, and
what is not done yet.

## The suite runner

`suite/runner.c` is `lua-test`: the Lua library, the files of the pinned
test suite, `suite/driver.lua` and `suite/cases.txt`, all inside one
program (`tools/nonos_lua/embed.py` writes the table). It writes the suite
under `/tmp/lua-test` and runs one file of the suite a case, each in a new
Lua state set up as `lua.c` sets its state up. `driver.lua` runs the file as
`all.lua` runs it for user tests (`_U=true`): `_soft`, `_port` and `_nomsg`
set, no internal tests, the file loaded plain or through `string.dump` as
`all.lua` loads it, and its return value held where `all.lua` holds one.
A tool the Terminal starts has no environment: its arguments come with no
start header
([`userland/capsule_terminal/src/command/builtin/tool_argv.rs:26`](../../capsule_terminal/src/command/builtin/tool_argv.rs#L26 "argv")),
and the C library takes the environment from that header alone
([`userland/nonos_musl/overlay/crt/crt1.c:87`](../../nonos_musl/overlay/crt/crt1.c#L87 "env=")).
A program a shell starts has PATH, and `files.lua` asserts at its line 10
that PATH is a string. With no PATH set, `lua-test` sets it to `/capsules`
(`suite/shell_path.h`), the one directory the C library searches for a
program named without a slash
([`userland/nonos_musl/overlay/src/nonos/spawn.c:274`](../../nonos_musl/overlay/src/nonos/spawn.c#L274 "/capsules/"));
a PATH that is set is kept.
`cases.txt` lists the 28 files `all.lua` runs in that mode and the two it
names and does not run (`main.lua`, `big.lua`); `build.sh` refuses a list
that names other files than `all.lua` does.

Records are in the shape of the libc-test runner: `RUN N NAME`, then `PASS
NAME` or `FAIL NAME (WHY)`, `SKIP NAME: WHY`, `CRASH NAME` on a resume for a
file that ended the process or was stopped, `BATCH` where a batch of about
240 s stops, and `SUMMARY total 30 pass P fail F crash C timeout 0 skip 2`.
The runner has no time limit of its own for a file: the suite sets and
reads debug hooks, so a hook of the runner would change what it tests.
`lua-test`, `lua-test N` and `lua-test resume` start from the first case,
from case N, or from the place in `/tmp/lua-test.at`. After `lua-test N` the
counts of the summary are those of the cases from N on, and its total is
still the size of the whole list; N one past the last case runs none and
gives that summary, which is where a new boot starts once the last case was
begun and not ended (`tools/nonos_libc_compare/rounds.py`). `lua-test` and `lua-test N` start a new
run and clear `/tmp/lua-test.done`, the mark of a finished one; `lua-test
resume` after that mark only says the run is complete.

`userland/capsule_lua_test` carries `lua-test` as a development tool, and
`test/lua-test.steps` drives it on a booted image.

## Tests

`test/run.sh [out [arch]]` checks, on the build machine:

- for either machine, `lua`, `luac` and `lua-test` are static PIEs with
  relative relocations alone and every trap in the C library; none names
  `dlopen`; `test/trap.c`, which traps by itself, is refused as an object
  and as a program;
- on x86_64, `suite/check.sh` holds the runner over the small suite of
  `suite/fixture/`: each verdict, what `driver.lua` holds a file to (its
  return value, the global `debug` left alone, the load through
  `string.dump`, stripped or not), a file that ends the process resumed as
  a CRASH, the summary, the done mark, the batch stop, a start from a given
  case, a case list that is not readable, and PATH: `/capsules` for a run
  started with no environment, a PATH that is given kept;
- on x86_64, `all.lua` with `_U=true` reaches `final OK !!!` on the C
  library of the host; on the stock musl it ends as `test/all.expected`
  says, plain and under the probe;
- on x86_64, `lua-test` gives the records of `test/lua-test.expected`, plain
  with no environment as the Terminal starts it, and under the probe with
  the environment of the host; the probe leaves no call without a case;
  `test/unanswered.c` shows the probe naming and refusing a call with no
  case, `test/refused.c` shows it giving the errno of the C library for the
  three refusals it holds a program to, and `os.clock` reads a time of 0
  or more under it.

The results stay in `OUT/test`. At this release the Linux reference and the
probe both give `SUMMARY total 30 pass 27 fail 1 crash 0 timeout 0 skip 2`,
the failure `literals.lua`, and the probe refuses `mmap` (ENODEV) and
`mremap` (ENOSYS) on the way. The probe predicts a booted run and is no
evidence of one.

`tools/nonos_lua/test_lua.py` checks the pins, the fetch and the suite
table. `tools/nonos_libc_compare` reads the records under `--suite lua`.

## Not done yet

- No row gates the booted run of 2026-12-15 (total 30, pass 27, fail 1,
  skip 2, the same as Linux): it is in
  [runtime suites booted](../../../docs/release/0.9.4/runtimes-booted.md#results).
- The runner stops a batch when the monotonic clock stops answering; no
  test makes that clock fail.
- The aarch64 programs are built and checked as files; no aarch64 program
  was run, on a host or on NONOS.
- The Nix derivation (`upstream.lua-test` in `tools/nix/capsules.nix`) was
  not built.
