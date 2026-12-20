# nonos_lua: building and running

This page covers how Lua is built for NONOS, how it runs, and what it asks
of the C library.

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
  ([`userland/nonos_lua/build.sh:63`](../build.sh#L63 "LUA_USE_POSIX"));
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
([`userland/nonos_musl/overlay/src/nonos/sys.c:756`](../../nonos_musl/overlay/src/nonos/sys.c#L756 "__nonos_syscall")),
which answers it from NONOS calls and services or refuses it with a fixed
errno.

| Part of Lua | On NONOS |
|---|---|
| memory (`lua_Alloc`) | `realloc` and `free` in the C library |
| `io` | stdio in the C library, files through vfs_pool |
| `os.time`, `os.date` | `time`, `strftime` in the C library; with no file mapped, the zone is UTC |
| `os.clock` | `clock` in the C library, which reads the CPU time the kernel keeps for the process |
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

Two of those cases refuse what the suite asks. The probe refuses the same
way (`test/rules.h`), and the records of the suite stay the same under it:

- A shared mapping of a file: `mmap` answers ENODEV for one
  ([`userland/nonos_musl/overlay/src/nonos/map_file.c:62`](../../nonos_musl/overlay/src/nonos/map_file.c#L62 "ENODEV")).
  The C library maps `/etc/localtime` shared for `os.date` and `os.time`; refused,
  it keeps UTC.
- `mremap` answers ENOSYS
  ([`userland/nonos_musl/overlay/src/nonos/sys.c:656`](../../nonos_musl/overlay/src/nonos/sys.c#L656 "mremap")),
  and `realloc` copies instead.

`execve` has a case that is a bare ENOSYS as well; the one `execve` of each
run is the start of the program, which the probe lets through.

What the probe cannot show:

- The probe copies two refusals by argument, the mapping of a file above
  and a clock the C library does not keep, and the cases that are a bare
  ENOSYS. Any other argument a case refuses on NONOS goes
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
