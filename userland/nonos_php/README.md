# nonos_php: PHP for NONOS

PHP 8.4.28 (`tools/nonos_php/source.py`) built as a native NONOS program on
the NONOS C library (`userland/nonos_musl`): `php`, the command line
program, with the extensions below linked in, and `libphp.a`, the library
`suite/` links `php-test` against. The PHP source is compiled as released,
with no patch. Nothing here runs under the Linux personality. It builds for
x86_64 and aarch64. This page is for someone building PHP for NONOS or
checking what was built and run.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_php/build.sh target/nonos_php
```

For aarch64, each step takes the machine, and each output has a directory
of its own:

```
userland/nonos_musl/build.sh target/nonos_musl-aarch64 aarch64
NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_php/build.sh target/nonos_php-aarch64 aarch64
```

`build.sh` takes the source from `python3 -m nonos_php` (run in `tools/`),
which fetches `php-8.4.28.tar.xz` from www.php.net into `target/src-cache`
(`NONOS_SRC_CACHE`), refuses it unless its sha256 is the pinned one (the
sha256 the release list of php.net publishes), and unpacks it under
`target/php`, refusing links and paths that leave the tree. zlib 1.3.1 is
the release `tools/nonos_java/pins.py` pins, fetched and checked the same
way (`python3 -m nonos_php --zlib`). The output is `OUT/php`, the build tree
`OUT/build` with `libs/libphp.a`, zlib in `OUT/deps`, and `OUT/native`, what
the native check printed. `JOBS` (default 2) is the make parallelism.

## How it is configured

A cross build: configure runs on the build machine with `--host` and the
arguments of `configure.args`, one a line, each group with its reason
([`userland/nonos_php/build.sh:61`](build.sh#L61 "configure")). Where
configure would run a program it made to find something out, it cannot, and
guesses; `config.nonos` gives the answer of each such check instead, as a
cache variable, each with its reason: no `dlopen`, the `fopencookie` seeker
of musl, little endian, a stack that grows down (so the engine checks the
stack limit), a 64-bit `intmax_t` and the stdio of musl. zlib comes first,
built by `zlib.sh` with the same `nonos-cc`
([`userland/nonos_php/build.sh:55`](build.sh#L55 "zlib.sh")).

Every object and archive of the build and `libz.a` are then held to
`tools/nonos-native-check objects`: one that traps by itself, `syscall` on
x86_64 or `svc` on aarch64, stops the build
([`userland/nonos_php/build.sh:72`](build.sh#L72 "objects")). `php` is kept
only as a static PIE with no loader named, relative relocations alone, and
every function that traps the function of that name in the NONOS C library
([`userland/nonos_php/build.sh:73`](build.sh#L73 "program")).

`host.sh` builds the same release with the same arguments for the build
machine, over the stock musl of the version `userland/nonos_musl/build.sh`
pins (`userland/nonos_lua/test/host-musl.sh` makes that compiler): the
Linux reference of `suite/` and the program the call probe runs.

## What is built and what is not

Built: Core, ctype, date, filter, hash, json, mbstring, pcre with the
bundled PCRE2, random, Reflection, SPL, standard, tokenizer and zlib, and
the `cli` and `embed` SAPIs.

| Not built | Why |
|---|---|
| OPcache and its JIT | OPcache is a `zend_extension` that 8.4 builds as a shared object only, and NONOS has no dynamic loader; its JIT writes machine code into memory and runs it, which NONOS does not let a program do |
| the PCRE JIT | the same: it writes machine code and runs it (`--without-pcre-jit`) |
| `dl()` and shared extensions | no dynamic loader on NONOS; `dlopen` is never linked |
| mbregex (`mb_ereg` and the like) | needs Oniguruma, a library outside the release; mbstring is built without it |
| cgi, fpm, phpdbg | servers and a debugger that start or serve other processes; the CLI is the program NONOS runs |
| curl, openssl, sockets, sodium, intl, gd, sqlite3, pdo, xml, dom, readline and the other extensions | each needs a library outside the release or the network; the build takes only extensions that need neither, zlib aside |
| PEAR | an installer that fetches over the network |

How PHP meets the calls of NONOS, and which calls it makes, is in
[`calls.md`](calls.md).

Installed, PHP is one file, `bin/php`: 7 497 272 bytes on x86_64 and
7 579 696 on aarch64, stripped with `llvm-strip`. `build.sh` leaves it unstripped for the checks, 21 695 760
bytes with its debug sections, which is past the 16 MiB the kernel loads
(`ELF_MAX`, [`bounds.rs:27`](../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")).

## Tests

`test/run.sh [out [arch]]` checks, on the build machine:

- for either machine, the build is for that machine, with exactly the
  extensions of `configure.args`, no dynamic loading, no PCRE JIT and no
  OPcache; `php` passes `tools/nonos-native-check program` and names
  neither `dlopen` nor `dlsym`; `trap.c` of `userland/nonos_perl/test`,
  which traps by itself, is refused as an object and as a program;
- on x86_64, `php_config.h` of the cross build is that of the build machine
  but for dynamic loading and the CPU builtins of the two compilers;
  `test/host.sh` runs `exec`, `shell_exec`, `system`, `popen` and
  `proc_open` under the call probe, each of which must fail, and
  `php-test` of `suite/` under the probe, which must give the records of
  `test/php-test.expected` with no call left without a case and the
  refusals of `test/refused.expected`.

The results stay in `OUT/test`. Which tests `php-test` runs, and which it
leaves out and why, is in [`test/README.md`](test/README.md); the runner is
in [`suite/README.md`](suite/README.md). The probe predicts a booted run
and is no evidence of one.

`tools/nonos_php` holds the pin, the fetch, the selection of tests, the
reading of a `.phpt` and the pack, with their tests (`test_*.py`).

## Not done yet

- The booted run of source tree `bcdd5b5080746876055cc703962d020afd4b2cee` (image sha256
  `92044a0c24f98da72d8aabd3df37ada72302af01ac27dc67cdcd72c10586200e`, KVM with 8 CPUs and 8 GB, serial log
  sha256 `bbf017f58aaefbfde94b0e539f3277c6a0822def2611c60d4451db3ad7317f3c`) gives total 7120, pass 6840,
  fail 0, crash 0, timeout 0, skip 280, every case reached in one boot: the same as Linux. No row gates a
  booted run. The image of 2026-12-15 had no room for the suite under `/tmp/php-test`
  ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- Starting a program from PHP is not possible: there is no fork on NONOS,
  and `exec`, `system`, `popen` and `proc_open` start every program through
  one.
- The aarch64 program is built and checked as a file; no aarch64 program
  was run, on a host or on NONOS.
- The Nix build builds this directory only for `php-test`
  (`upstream.php-test` in `tools/nix/capsules.nix`).
