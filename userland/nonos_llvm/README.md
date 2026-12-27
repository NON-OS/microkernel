# nonos_llvm: clang and ld.lld for NONOS

The recipe that cross builds clang and ld.lld of LLVM 21.1.8, the release
`tools/nix/pins.nix` takes its toolchain from, for the x86_64 NONOS user
target: static PIEs on the NONOS C library (`userland/nonos_musl`) and
libc++ of `userland/nonos_libcxx`, with the X86 and AArch64 back ends, the
clang resource headers and a driver config that finds the NONOS C library
beside them. cc-test (`userland/capsule_cc_test`) carries the result and
compiles, links and runs hello world and SQLite with it. So far only the
proof of the recipe has run (configured, LLVMSupport and the driver
objects compiled, below); the full build that links clang, ld.lld and
cc-test is a job of the build runner.

| File | What it does |
|---|---|
| `build.sh` | cc-test against a toolchain, made first when there is none, or with `NONOS_LLVM_PROOF=1` the proof of the recipe |
| `toolchain.sh` | clang and ld.lld with what cc-test links against, which no file of `cc/` or `test/` reaches |
| `source.sh` | the pinned tree both builds read, held to its sha256 and patched |
| `host.sh` | llvm-min-tblgen, llvm-tblgen and clang-tblgen for the build machine |
| `cross.sh` | the CMake configuration of the cross build, and what it leaves out |
| `carry.sh` | the layout carried on NONOS |
| `x86_64-nonos-user.cfg` | the driver config of `clang --target=x86_64-nonos-user` |
| `patches/0001-driver-nonos-user-target.patch` | the two changes to the clang driver |
| `sqlite/build.sh` | Tcl, zlib and the SQLite test suite for cc-test, and its drive |
| `cc/` | cc-test: runner, steps, ELF check, in-process driver, CMake project |
| `test/` | the Linux reference, the inputs and expected outputs, the steps file |

The toolchain is a build of its own, kept by the Nix build as
`nonos-upstream-cc-toolchain`: its archives, the headers the cross build
generated and the carried layout. `build.sh` configures the cross build
again with cc-test, puts those in place and compiles only the files of
`cc/`, then links cc-test against the archives: an edit to cc-test or
its tests builds none of clang again.

The tarball is held to its sha256 in `tools/nonos_llvm/pins.py`, the same
bytes `userland/nonos_libcxx/build.sh` checks; the SQLite amalgamation
3.50.4 is pinned there too, by sha256 and the SHA3-256 sqlite.org lists,
and so are the source tree of the same release, Tcl 8.6.16 and zlib 1.3.1,
which the test suite of SQLite needs.

## The test suite of SQLite

`sqlite/build.sh OUT [nonos|host]` builds Tcl and zlib for the target and
testfixture with the makefile of SQLite, then lays out
`OUT/drive/sqlite`: `src/`, `ext/` and `test/` of the release, `gen/` (what
the build generated), the Tcl library `tcl8.6/`, and `cc-args.txt`, the
compile line of testfixture with each path of the drive written `@D`
(`tools/nonos_llvm/sqlite_args.py`). cc-test carries `libtcl8.6.a`,
`libz.a` and their headers (`tools/nonos_llvm/pack.py --sqlite`), and
reads the rest from the drive: `/pkg/sqlite` on NONOS, `CC_TEST_SQLITE` for
the Linux reference. On NONOS `OUT/drive` rides a packages drive, packed
and signed for a development image as `userland/nonos_js/test262/drive.sh`
packs the test262 tree. The suite ends the whole run when a file it gave
mode 0000 is still writable, as it is to root (`test/attach.test:768` of
the release), so the Linux reference runs as another user.

## The target

`--target=x86_64-nonos-user` is taken by the patched driver as
`x86_64-nonos-linux-musl`, so the Linux toolchain of the driver compiles
and links (ld.lld, no gcc), while the config file is still found by the
name given, `bin/x86_64-nonos-user.cfg`. The config sets the sysroot
`../nonos/x86_64`, `-fPIE`, the stack protector and stack clash checks of
nonos-cc, and a link of one static PIE with no loader and only relative
relocations, in the order nonos-cc uses: `crt1.o` and `crti.o` before the
inputs, then libc++, libc++abi, libunwind, `libc.a`, the compiler-rt
builtins and `crtn.o` after them, all from that sysroot. Lines that start
with `$` reach a link alone, after its inputs (clang 20 and later read
them); the two start files are head lines, which a compile claims unused
without a warning, as it does every option of a config file.

The second change of the patch: the driver names ld.lld without asking
whether the file is executable, since on NONOS `access` with `X_OK` is
EACCES for every file (`userland/nonos_musl/overlay/src/nonos/fd.c`).

The default target of the NONOS clang is `x86_64-nonos-user`; the AArch64
back end is built in, so the same clang emits aarch64 objects for a
sysroot that holds an aarch64 C library.

## What is left out, and why

| Left out | Why |
|---|---|
| plugins (`LLVM_ENABLE_PLUGINS`, `CLANG_PLUGIN_SUPPORT`) | NONOS has no dynamic loader and no dlopen |
| every JIT and ORC user: lli, clang-repl, llvm-jitlink, llvm-rtdyld | NONOS maps no page writable and executable, and mprotect never gains execute on a page that held data: MkMprotect answers EACCES (`userland/nonos_musl/README.md`) |
| zlib, zstd, libxml2, libedit, curl, libpfm | none is built for NONOS |
| backtraces | the C library has no execinfo |
| the static analyzer, the Objective-C rewriter | not needed to compile C and C++, and they add to clang |

Threads are on: LLVM and lld use the pthreads of the C library, which
start threads with MkThreadSpawn. The build type is `MinSizeRel`, as size
is the limit that matters (below).

## Size

`build.sh` writes `sizes.txt`: each stripped program against `ELF_MAX`,
16 MiB (`src/syscall/microkernel/capsule_load/bounds.rs`), the bound of
every call that takes an image from user memory. No NONOS clang has been
linked, so its size is not measured; the estimate is the clang front end
the build machine carries, LLVM 18 as a stripped shared object, of
64 796 088 bytes, about four times the bound. A static MinSizeRel clang 21
can differ either way, so clang and ld.lld are expected, not yet shown, to
be over it. `adr/0006-clang-lld-image-bound.md` records what follows:
clang and ld.lld as programs of the store wait on ADR 0004, and cc-test, a
tool the kernel starts from the pieces of a development kernel, is bounded
by the loader span instead.

## cc-test and spawning

cc-test runs clang and ld.lld of this build as libraries in its own
process (`cc/drive.cpp`): the driver builds the jobs from the config,
each compile job runs as `clang -cc1` in the same process, and each link
job goes to `lld::lldMain` with the arguments the driver made. A command
of more than one job keeps every `-cc1` job in the process (the driver of
LLVM would move them to children), and a job that is neither `-cc1` nor
the link is refused with its reason. Before each `-cc1` job the global
options of LLVM are set back to their defaults, as the clang program does,
and the job runs with `-no-disable-free`, so a process that compiles
SQLite and its shell frees each front end when it is done. This is the
route open to cc-test: the C library serves `posix_spawn` only of signed
programs and only for a caller holding ProcessSpawn
(`userland/nonos_musl/overlay/src/nonos/spawn.c`), fork and exec are
ENOSYS, and cc-test holds the capabilities of a sandbox test tool. For the
same reason the three run steps and `sqlite.veryquick` record the errno of
`posix_spawn` on NONOS until the proposal of ADR 0006 is reviewed. Each run step starts its
program in `<run>/child/<k>`, with an empty `out/` and the files it names
(`cc/child.c`), never in the tool.

## Steps

| Step | What it does |
|---|---|
| `hello.compile`, `hello.link` | `test/hello.c` to `out/hello` |
| `hello.elf` | the ELF check: ET_DYN, no PT_INTERP, every relocation relative (`cc/elf.c`) |
| `sqlite3.compile`, `shell.compile`, `sqlite3.link` | the amalgamation and its shell to `out/sqlite3`, no extension loading |
| `sqlite3.elf` | the same check |
| `hello.run` | `out/hello`, its output against `hello.expected` |
| `sqlite3.memory` | `test.sql` on `:memory:`, against `memory.expected` |
| `sqlite3.file` | the same on `out/test.db`, then the file opened again, against `file.expected` |
| `testfixture.build` | testfixture from the drive with `cc-args.txt`, to `out/tf/testfixture` (`cc/sqlite.c`) |
| `testfixture.elf` | the same check |
| `sqlite.veryquick` | `test/veryquick.test` of the drive in testfixture, its last `N errors out of M tests` |
| `run.links` | the links of a rooted tool (`cc/links.c`): `out/l` naming `x` read through it; `test/link_probe.c` linked by ld.lld from `out/libx.so` alone, a link naming the linker script `libx.so.1`; a link in the child directory read by the tool and EACCES to the probe run there; links naming `../../..` and `/etc` EPERM; the refusals checked on NONOS alone |

testfixture has a directory of its own: the suite runs its shell tests
with a `sqlite3` it finds beside testfixture, and `out/sqlite3` of the
earlier steps is another build. `sqlite.veryquick` starts testfixture as
the run steps start their programs, in `<run>/child/<k>`.

## How it is checked

| What | Command |
|---|---|
| the recipe, cheaply | `NONOS_LLVM_PROOF=1 userland/nonos_llvm/build.sh OUT` |
| the SQLite suite, for the Linux reference | `userland/nonos_llvm/sqlite/build.sh SQ host` |
| the Linux reference | `CC_TEST_SQLITE_BUILD=SQ userland/nonos_llvm/test/host.sh OUT`, records in `test/cc-test.expected` |
| the ELF check | `userland/nonos_llvm/test/check.sh NONOS_MUSL OUT` |
| pins, sizes, unpacking, the pack, the child directories | `python3 -m unittest discover -s tools/nonos_llvm -t tools` |
| a NONOS run against Linux | `python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG --suite cc` |

Nothing here has run on NONOS: the full build and the booted run are jobs of the build runner.
