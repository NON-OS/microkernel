# nonos_libcxx: the C++ runtime for NONOS

LLVM C++ runtime, libc++, libc++abi and libunwind, built as static
archives on the NONOS C library (`userland/nonos_musl`) for x86_64 and
aarch64, with `nonos-c++`, which compiles and links a C++ program as
`nonos-cc` does a C one. The release is LLVM 21.1.8, the one
`tools/nix/pins.nix` pins as `llvmPackages_21`.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl                  # or target/nonos_musl-aarch64 aarch64
userland/nonos_libcxx/build.sh target/nonos_libcxx              # or target/nonos_libcxx-aarch64 aarch64
target/nonos_libcxx/nonos-c++ -std=c++23 -O2 -o app app.cc
```

Pass `-fexperimental-library` to enable the experimental declarations and link
`libc++experimental.a` from the same sysroot.

`build.sh` fetches the project tarball of the release, held to the sha256 it
pins (`LLVM_DL` names a directory that already holds it), unpacks only the
trees a runtimes build reads, and installs the three runtimes into a copy
of the C library sysroot (`$OUT/sysroot`). It needs clang 19 or later, as
libc++ 21 does: the dev shell clang 21 is.

## How it runs

| Part | On NONOS |
|---|---|
| allocation, strings, containers, iostreams, `std::format`, `std::filesystem` | the C library: files over vfs_pool, the heap over MkMmap |
| `std::thread`, `std::mutex`, `std::condition_variable` | pthreads over MkThreadSpawn and the futex of the kernel |
| `std::atomic::wait` and `notify` | `syscall(SYS_futex)`, which the C library serves (`<linux/futex.h>` in its overlay names the operations) |
| exceptions | libc++abi over the libunwind of LLVM. `nonos-c++` links with `--eh-frame-hdr`, and libunwind finds the index through `dl_iterate_phdr`, over the program headers crt1 passes as AT_PHDR |
| shared libraries | none: NONOS has no dynamic loader, so `nonos-c++ -shared` is refused, as `nonos-cc -shared` is |

Every program `nonos-c++` links is a static PIE whose only relocations are
relative, as the loader of the kernel applies them.

## Native, checked

The runtime reaches the kernel only through the C library. `build.sh` ends
by holding `libc++.a`, `libc++abi.a`, `libc++experimental.a` and
`libunwind.a` to `tools/nonos-native-check objects`: an archive member with
a trap of its own (`svc` on aarch64; `syscall`, `sysenter` or `int` on
x86_64, where the kernel keeps a user-callable gate at vector 0x80; read
with `llvm-objdump`) stops the build and removes the archives.

```
userland/nonos_libcxx/test/check-native.sh                                    # x86_64
userland/nonos_libcxx/test/check-native.sh target/nonos_libcxx-aarch64 aarch64
```

checks the archives again, links `test/native/program.cc` (streams, a
thread, an atomic wait, the clock, an exception) and holds it to
`tools/nonos-native-check program`: a static PIE for the machine, no
loader, only `R_X86_64_RELATIVE` or `R_AARCH64_RELATIVE` relocations, every
trap in a function of the C library. A name does not make a function one of
the C library: each function that traps is compared, instruction for
instruction, with the function of that name in `libc.a` or the start files
(`tools/nonos_native_check/traps.awk`), and before any program is taken the
check must refuse `tools/nonos_native_check/traps.c`, whose functions trap
under a name of their own, under a public name of the library, under the
name of a file-local function of it, and on x86_64 through the legacy
interrupt gate of the 32-bit system call and `sysenter`. `test/native/trap.cc`, which traps by itself, must be refused
as an object and as a program. `test/build-libcxx-test.sh` holds the test
program it links to the same check before it writes it. Nothing is run, so
the check is the same for both machines; the build machine runs no aarch64
program. `make nonos-mk-native-check` runs the check of every runtime that
is built, for both machines.

## libc++'s own tests

`test/build-libcxx-test.sh LIBCXX OUT [arch]` builds the tests of libc++ (`libcxx/test/std` of the same
release, under `$OUT/src/libcxx` once `build.sh` has run) as one program, `OUT/libcxx-test`, as
`userland/nonos_musl/test/build-libc-test.sh` builds libc-test, and around the same runner:
`RUN`/`PASS`/`FAIL`/`CRASH`/`SKIP`/`TIMEOUT` lines, a `SUMMARY`, and `libcxx-test resume` after
a test that ends the process.

- `tools/nonos_libcxx_tests` chooses the tests: each `*.pass.cpp` whose `UNSUPPORTED`, `XFAIL`
  and `REQUIRES` lines admit it under one feature set (C++23, libc++ 21 with every part on,
  clang 21, no locale beyond C and POSIX, no long tests), the same for NONOS and for the Linux
  baseline, so both run one list. Of 7146 tests, 6630 are chosen; the rest are `SKIP` lines,
  each with why (`OUT/skips.txt`).
- Each test is compiled as C++23, its `main` renamed, and every other symbol it defines given
  the name of the test as a prefix, COMDAT groups with it, so the inline function of no test stands in for
  another. The `operator new` and `delete` a test replaces (`count_new.h`) and the counter they
  share stay named and are made weak: one copy serves the program. A failed `assert` fails its
  test and the run goes on (`test/assert_glue.c`).
- A test that does not compile is a `SKIP` line, "does not build"
  (`OUT/build-failures.txt`, its compiler output beside its object).
- `CXX` and `CC` default to `nonos-c++` and `nonos-cc`; the Linux baseline sets both to the
  host compiler with a libc++ of the same release. Tests that import `std` or `std.compat`
  use module sources installed beside the matching runtime. Set `TEST_MODULES` to that
  directory when the baseline runtime lives elsewhere. `ONLY`, a regular expression over the names,
  builds one part (`std/containers`, `std/strings`, ...); `JOBS` compiles in parallel.
- For aarch64 the defaults are the compilers in `target/nonos_libcxx-aarch64` and
  `target/nonos_musl-aarch64`, and the symbols are renamed with `llvm-nm` and `llvm-objcopy`.
  `userland/capsule_libcxx_test` builds for the machine `NONOS_USER_TARGET` names.
- `cd tools && python3 -m nonos_libc_compare --suite libcxx-test LINUX_LOG NONOS_LOG` holds a
  booted run against the baseline test by test. Keep every Linux batch through the final
  `SUMMARY` so each verdict is present in the reference log.

