# nonos_lua: Lua for NONOS

Lua 5.5.1 (`tools/nonos_lua/pins.py`) built as native NONOS programs on the
NONOS C library (`userland/nonos_musl`): `lua`, `luac` and `lua-test`, the
interpreter with the official Lua test suite carried inside. The Lua source
is compiled as released, with no patch. Nothing here runs under the Linux
personality. It builds for x86_64 and aarch64. This page is for someone
building Lua for NONOS or checking what was built and run.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_lua/build.sh target/nonos_lua
```

For aarch64, each step takes the machine, and each output has a directory
of its own:

```
userland/nonos_musl/build.sh target/nonos_musl-aarch64 aarch64
NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_lua/build.sh target/nonos_lua-aarch64 aarch64
```

`build.sh` takes the source and the test suite from `python3 -m nonos_lua`
(run in `tools/`), which fetches `lua-5.5.1.tar.gz` and
`lua-5.5.1-tests.tar.gz` from www.lua.org into `target/src-cache`
(`NONOS_SRC_CACHE`), refuses each unless its sha256 is the pinned one, and
unpacks each under `target/lua`. It then:

- compiles every file of `src/` with `nonos-cc` and `-DLUA_USE_POSIX`
  ([`userland/nonos_lua/build.sh:63`](build.sh#L63 "LUA_USE_POSIX"));
- refuses any object that holds a trap of its own, `syscall` on x86_64 or
  `svc` on aarch64 (`check-object.sh`);
- links `lua`, `luac` and `lua-test` with `nonos-cc`, and keeps each only as
  a static PIE with no loader named, relative relocations alone, and every
  function that traps one of the C library or its start files
  (`check-built.sh`).

`build.sh OUT linux` builds the same three for the Linux host with the
compiler `LUA_HOST_CC` names, unchecked. `test/host-musl.sh` makes such a
compiler over the stock musl of the version `userland/nonos_musl/build.sh`
pins; that build is the reference the NONOS results are held against.

## How it runs

Lua is ISO C over the C library, so a Lua program on NONOS makes no call of
its own: every request goes through a C library function, and from there
through `__nonos_syscall`
([`userland/nonos_musl/overlay/src/nonos/sys.c:746`](../nonos_musl/overlay/src/nonos/sys.c#L746 "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno.

| Part of Lua | On NONOS |
|---|---|
| memory (`lua_Alloc`) | `realloc` and `free` in the C library |
| `io` | stdio in the C library, files through vfs_pool |
| `os.time`, `os.date` | `time`, `strftime` in the C library; with no file mapped, the zone is UTC |
| `os.clock` | `clock` in the C library, which has no processor time: the answer is always `-1e-06` |
| `os.tmpname` | `mkstemp` |
| `os.getenv` | `getenv`, over the `env=` words of the start header; a tool the Terminal starts gets none, so every name reads nil |
| `os.execute`, `io.popen` | `system` and `popen`, which spawn `/bin/sh` through `posix_spawn` |
| `package.loadlib`, C modules | refused: no `LUA_USE_DLOPEN`, so `loadlib.c` answers `dynamic libraries not enabled` |
| Lua modules (`require`) | `package.path`, read as files |

NONOS has no dynamic loader, so `package.loadlib` returns nil with that
message and the kind `absent`, and `require` of a C module fails with it.
`test/run.sh` holds the refusal on the Linux build and holds that no NONOS
program names `dlopen`.

## What the C library is asked

The objects of `lua`, `luac` and `lua-test` name C library symbols they do
not define, functions and `stdin`, `stdout` and `stderr` among them: 113 on
x86_64 and 112 on aarch64, where `ceil` and `floor` are compiled in place
and the stack guard is a variable (counted with `nm -u` over the objects).
Each is defined in the NONOS `libc.a` of its machine, and the three
programs link with no name missing.

On the Linux reference build the two runs of the suite make 26 different
Linux calls, 24 under `lua-test` and 15 under `all.lua` (counted with
`strace -c`): arch_prctl, brk, chdir, clock_gettime, close, dup2, execve, fcntl, fstat,
ioctl, lseek, mkdir, mmap, mremap, munmap, open, read, readv, rename,
rt_sigaction, rt_sigprocmask, set_tid_address, stat, unlink, write and
writev. `__nonos_syscall` has a case for each, and the call probe
(`test/probe.sh`) leaves none without one.

Three of those cases refuse what the suite asks. The probe refuses the same
way (`test/rules.h`), and the records of the suite stay the same under it:

- `clock`, behind `os.clock`: `clock_gettime` answers EINVAL for the
  processor time of the process, since none is kept
  ([`userland/nonos_musl/overlay/src/nonos/sys.c:81`](../nonos_musl/overlay/src/nonos/sys.c#L81 "CPU time")).
  `clock` then returns -1 and `os.clock` returns `-1e-06` each time. The
  suite only prints times with it. This is the one C library call Lua needs
  that NONOS does not serve: a Lua program that measures with `os.clock`
  reads a constant.
- A mapping of a file: `mmap` answers ENODEV unless the mapping is anonymous
  ([`userland/nonos_musl/overlay/src/nonos/map.c:75`](../nonos_musl/overlay/src/nonos/map.c#L75 "nothing maps a file")).
  The C library maps `/etc/localtime` for `os.date` and `os.time`; refused,
  it keeps UTC.
- `mremap` answers ENOSYS
  ([`userland/nonos_musl/overlay/src/nonos/sys.c:647`](../nonos_musl/overlay/src/nonos/sys.c#L647 "mremap")),
  and `realloc` copies instead.

`execve` has a case that is a bare ENOSYS as well; the one `execve` of each
run is the start of the program, which the probe lets through.

What the probe cannot show:

- The probe copies two refusals by argument, the two above, and the cases
  that are a bare ENOSYS. Any other argument a case refuses on NONOS goes
  through to Linux unseen. `brk` is one such difference: the case answers 0
  and `malloc` maps its memory, where Linux moves the break.
  With `NONOS_PROBE_LIBRARY=1` the probe also follows two rules of the C
  library past its cases (`test/rules_library.h`): a thread `clone` goes
  through and `mprotect` goes through only where `map.c` serves it. The
  runs on this page are made without them.
- `os.execute` and `io.popen` are not run by the portable mode of the
  suite. Both need a `/bin/sh` to spawn.
- `setlocale` in musl takes any locale name and keeps the C number format.
  `literals.lua` line 300 asks for `pt_BR` and then reads `3,4` as a number,
  so it fails on the stock musl on Linux and is expected to fail the same
  way on NONOS. `all.lua` stops at that line on musl; it reaches `final OK
  !!!` on the C library of the build host.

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
([`userland/capsule_terminal/src/command/builtin/tool_argv.rs:26`](../capsule_terminal/src/command/builtin/tool_argv.rs#L26 "argv")),
and the C library takes the environment from that header alone
([`userland/nonos_musl/overlay/crt/crt1.c:87`](../nonos_musl/overlay/crt/crt1.c#L87 "env=")).
A program a shell starts has PATH, and `files.lua` asserts at its line 10
that PATH is a string. With no PATH set, `lua-test` sets it to `/capsules`
(`suite/shell_path.h`), the one directory the C library searches for a
program named without a slash
([`userland/nonos_musl/overlay/src/nonos/spawn.c:302`](../nonos_musl/overlay/src/nonos/spawn.c#L302 "/capsules/"));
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
  three refusals above, and `os.clock` prints `-1e-06` under it.

The results stay in `OUT/test`. At this release the Linux reference and the
probe both give `SUMMARY total 30 pass 27 fail 1 crash 0 timeout 0 skip 2`,
the failure `literals.lua`, and the probe refuses `clock_gettime` (EINVAL),
`mmap` (ENODEV) and `mremap` (ENOSYS) on the way. The probe predicts a booted run and is no
evidence of one.

`tools/nonos_lua/test_lua.py` checks the pins, the fetch and the suite
table. `tools/nonos_libc_compare` reads the records under `--suite lua`.

## Not done yet

- No booted run yet: nothing above ran a NONOS program.
- `os.clock` has no processor time to read on NONOS and answers `-1e-06`.
- The runner stops a batch when the monotonic clock stops answering; no
  test makes that clock fail.
- The aarch64 programs are built and checked as files; no aarch64 program
  was run, on a host or on NONOS.
- The Nix derivation (`upstream.lua-test` in `tools/nix/capsules.nix`) was
  not built.
