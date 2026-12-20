# nonos_java: OpenJDK HotSpot on the NONOS C library

The recipe for OpenJDK 25.0.5+8 (`tools/nonos_java/pins.py`) as a static
JDK for NONOS on x86_64: HotSpot, the Zero variant, and the native
libraries of ten modules, compiled by `nonos-cc` and `nonos-c++` against the
NONOS C library (`userland/nonos_musl`) and C++ runtime
(`userland/nonos_libcxx`), and linked with the launcher into one static
PIE, `bin/java`, beside a runtime image of the classes. NONOS has no shared
libraries and no dynamic loader, so there is no `libjvm.so`, no
`libjava.so` and no `dlopen` of either: the program is the runtime.

What this directory holds and what has been done with it:

- Checked on a Linux host without building the JDK (`test/host.sh`): the
  pins, the unpack, the zlib placement, the patch series applied with no
  fuzz to the pinned source, the jtreg tier 1 list, the symbol lookup of
  patch 0003 in a static PIE, `check-native.sh` on a made build tree,
  libffi built by `nonos-cc`, the commit of patch 0004 over the NONOS C
  library, the default options read from a runtime image, and the HotSpot
  files of patches 0010 and 0011 parsed for Zero, with the parts of patch
  0011 that run outside a VM checked.
- Not built from this tree. The JDK build is long (HotSpot alone is over a
  thousand C++ files) and is made on the build runner with `build.sh`.
- Not run on NONOS. The Zero VM writes no machine code and takes no fault
  on purpose (see "What the Zero VM does instead"); that it starts is a
  prediction until the booted run of `test/java-test.steps`.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_libcxx/build.sh target/nonos_libcxx
userland/nonos_java/build.sh target/nonos_java
```

The build machine is x86_64 Linux with clang and lld first on `PATH` (what
`userland/nonos_libcxx` needs), `llvm-objdump` and `llvm-readelf` (what
`tools/nonos-native-check` reads with), and the tools OpenJDK configure asks
for (autoconf, make, zip, unzip). `build.sh` runs these stages, each with
its output in `target/nonos_java/<stage>.log`, two jobs at a time, niced,
and stops before a stage when less than 12 GB of disk is free:

1. `python3 -m nonos_java` (run in `tools/`) fetches the source, the boot
   JDK, zlib and libffi into `target/src-cache` (`NONOS_SRC_CACHE`), refuses each
   unless its sha256 is the pinned one, and unpacks them. The source is the
   Debian orig tarball of openjdk-25 from deb.debian.org, held to the
   sha256 of `openjdk-25_25.0.5+8-1.dsc`; the boot JDK is the 25.0.2 build
   from download.java.net, which compiles the Java code and runs `jmod` and
   `jlink` on the build machine and is not part of the result; zlib 1.3.1
   is the release `userland/nonos_cpython/build.sh` pins, put in place
   because the Debian tarball leaves out the copy OpenJDK carries
   (`tools/nonos_java/bundled_zlib.py`); libffi 3.5.2 is the release
   `userland/nonos_cpython/build.sh` pins.
2. A copy of the source takes `patches/*.patch` with no fuzz, then zlib.
3. `libffi.sh` builds libffi with `nonos-cc` as a static library into
   `target/nonos_java/libffi` and checks every member with
   `tools/nonos-native-check objects`. The static trampolines of libffi
   are left out (`--disable-exec-static-tramp`): they map a page of the
   library file found through `/proc/self/maps`.
4. OpenJDK configure with `configure.args`, one argument a line:
   `--openjdk-target=x86_64-unknown-linux-musl`,
   `--with-toolchain-type=clang`, the libc++ sysroot of `nonos_libcxx`,
   `CC` and `CXX` set to `nonos-cc` and `nonos-c++`, the host clang as
   `BUILD_CC` and `BUILD_CXX`, `--with-jvm-variants=zero`,
   `--with-libffi` naming the libffi of stage 3, `--disable-fallback-linker`,
   `--enable-headless-only`, `--with-debug-level=release`,
   `--with-native-debug-symbols=none`, `--with-stdc++lib=static`,
   `--with-zlib=bundled`, the desktop libraries named bundled so configure
   does not ask the build machine for them, `--disable-cds-archive`,
   `--disable-generate-classlist`, `--disable-javac-server` and the version
   and vendor strings.
5. `make hotspot-static-libs`: `libjvm.a`, the static JDK configuration
   of OpenJDK: HotSpot as an archive, never a shared object.
6. `make <module>-static-libs` for each of `NATIVE_MODULES`.
7. `make static-launcher-only`: `nonos-c++` links the launcher, `libjvm.a`
   and the native archives, all of each (`--whole-archive`), into
   `build/support/static-native/launcher/java`.
8. `make java copy gendata`: the classes and data files of every module.
9. `image.sh`: one jmod for each module and `jlink` of the boot JDK make
   `target/nonos_java/jdk` (`lib/modules`, `conf`, `legal`, `release`), and
   the static launcher is installed as `jdk/bin/java`. `jlink` is given
   the options of `vm.options` (`--add-options`), which every run of the
   image starts with. The image targets of
   OpenJDK are not used: they link every native library as a shared object.
10. `check-native.sh`, below. A build that fails it is refused.

## What is built

HotSpot is the Zero variant: the bytecode interpreter written in C++, with
no template interpreter, no C1, no C2 and no JVMCI, and so no machine code
made at run time. Native methods are called through `ffi_call` of libffi
(`cpu/zero/interpreterRT_zero.cpp`), and `libffi.a` is linked into
`bin/java`. Of the collectors, Serial, Parallel, G1, Shenandoah and Epsilon
are built; Z is not available for Zero, and JFR is off by default for it
(`make/autoconf/jvm-features.m4`). The fallback linker of `java.lang.foreign` is not built
(`configure.args`): its upcalls are libffi closures, code written at run
time.

| Module | Native archives in `bin/java` |
|---|---|
| java.base | libjava, libjli, libjimage, libnet, libnio, libverify, libzip (with zlib), libsyslookup |
| java.instrument | libinstrument |
| java.management | libmanagement |
| java.prefs | libprefs |
| java.rmi | librmi |
| jdk.attach | libattach |
| jdk.jdwp.agent | libjdwp, libdt_socket |
| jdk.management | libmanagement_ext |
| jdk.net | libextnet |
| jdk.security.auth | libjaas |

`libjsig` is left out of the link (patch 0003). The native code of
java.desktop, java.security.jgss, java.smartcardio, jdk.crypto.cryptoki,
jdk.hotspot.agent, jdk.incubator.vector, jdk.jpackage and jdk.sctp is not
built: the classes of those modules are in the image, and a native method of
them has nothing to bind to. The image has no CDS archive and no class list.

## Patches

| Patch | What it changes |
|---|---|
| `0001-configure-without-desktop-libraries` | configure does not ask for fontconfig, CUPS and ALSA headers that no headless static build reads |
| `0002-precompiled-header-by-the-cxx-driver` | the HotSpot precompiled header is compiled by the C++ driver: `nonos-cc` has no libc++ headers |
| `0003-symbols-of-the-static-program` | the VM, libjava and the launcher find entry points in the symbol table of the program (`ProgramSymbols`, over `dl_iterate_phdr` and `DT_HASH`) where OpenJDK used `dlopen(NULL)` and `dlsym`; libjsig is left out |
| `0004-os-linux-without-a-linux-kernel` | `getcpu` by `syscall()` in place of a jump into the vsyscall page; `<elf.h>` for `<linux/elf-em.h>`; the path of the program from `AT_EXECFN` or `JAVA_HOME` in place of `dladdr`; commit by `mprotect` inside the reservation (`nonosMemory_linux.cpp`), uncommit in place; no warning for the missing `/proc/self/stat` |
| `0005-block-size-ioctl-from-the-c-library` | `BLKGETSIZE64` from `<sys/mount.h>`: the sysroot has no kernel headers |
| `0006-jimage-without-mapping-a-file` | `lib/modules` is read into anonymous memory when `mmap` of a file answers ENODEV |
| `0007-static-libraries-without-partial-linking` | a static library is an archive of its objects: `nonos-c++` has no relocatable link |
| `0008-upcall-thread-detach-by-a-thread-key` | a pthread key in place of a `thread_local` with a destructor, which needs `__cxa_thread_atexit_impl` |
| `0009-natives-without-dlsym` | the launcher and libnio name VM and C library functions outright; libjimage asks the VM for `ZIP_InflateFully` |
| `0010-code-cache-without-execute` | for Zero the code cache is reserved readable and writable, not executable |
| `0011-zero-without-faults` | `SafeFetch` reads nothing; OopStorage and `-Xcheck:jni` read without it; no stack guard pages; no safepoint polling page |

## Linux calls HotSpot and the JDK make by number

Each is a call of `syscall()` of the C library, which on NONOS is
`__nonos_syscall` (`userland/nonos_musl/overlay/src/nonos/sys.c`), so each is
answered there or refused with the errno a Linux kernel built without the
feature gives. No object traps into the kernel itself: `check-native.sh`
refuses one.

| Where | Call | NONOS C library |
|---|---|---|
| `os_linux.cpp` `os::Linux::gettid` | `gettid` | answered (`sys.c:631`) |
| `os_linux.cpp` `sched_getcpu_syscall` | `getcpu` (patch 0004) | answered, processor 0 (`sys.c:724`) |
| `os_linux.cpp` `numa_syscall_check` | `get_mempolicy` | no case: ENOSYS (`sys.c:733`), NUMA support stays off |
| `waitBarrier_linux.cpp` | `futex` | answered (`sys.c:678`) |
| `systemMemoryBarrier_linux.cpp` | `membarrier` | ENOSYS (`sys.c:725`); the VM goes on without it |
| `UnixNativeDispatcher.c` `fstatat_wrapper` | `newfstatat` | answered; not reached once `fstatat` is named outright (patch 0009) |

The C library answers by name, among the rest: `sysinfo` (`sys.c:695`),
from which `sysconf(_SC_PHYS_PAGES)` sizes the heap; `epoll`, `eventfd`
(the wakeup of the epoll `Selector`), `sendfile` and `copy_file_range`.
With no case and so ENOSYS: `inotify_init` and `inotify_add_watch` (the
file `WatchService`), `mincore` (HotSpot reads a failure on the primordial
stack as a page not mapped), and `fgetxattr` and the other attribute calls,
where a Linux kernel with a file system without attributes answers
EOPNOTSUPP instead.

## Checks

`check-native.sh [out [arch]]` checks a finished build on the build
machine with `tools/nonos-native-check`, without running it:

1. `libjvm.a` is the one under `variant-zero`: any other variant writes
   machine code and runs it, and is refused;
2. `objects`: no member of `libjvm.a`, of `libffi.a`, of the static archive
   of any native library and no launcher object traps into the kernel itself;
3. `program`: the static launcher is a static PIE with no loader and
   relative relocations alone, and every function in it that traps is,
   instruction for instruction, the function of that name in the NONOS C
   library; the check first proves on a trapping fixture that it sees one;
4. `jdk/bin/java` is that launcher, with a `DT_HASH` table and
   `JNI_CreateJavaVM`, `JNI_OnLoad_java`, `JIMAGE_Open` and `ZIP_Open`
   exported, which the runtime finds its parts by (patch 0003).

`test/host.sh WORK` checks, without the JDK build: the
`tools/nonos_java` suite (`python3 -m unittest discover -s
tools/nonos_java -t tools -p 'test_*.py'`, also in
`nonos-ci/run-static-checks.sh` and `tools/nix/checks.nix`); `bash -n` over
every script here; `python3 -m nonos_java.apply`, the series applied with
no fuzz to the files it changes of the pinned source; that
`test/jtreg-tier1.txt` is what `python3 -m nonos_java.tier1` gives; and
`test/symbols.sh`, the two files patch 0003 adds compiled as they are and
linked as the launcher is, over the stock musl of the release
`userland/nonos_musl` pins, built for the host: every exported name is
found at its own address and no other is; and `test/check-native-test.sh`,
`check-native.sh` on a build tree made from `test/fixture/` by `nonos-cc`
(`NONOS_MUSL`, built under WORK when unset): the tree passes, and a
trapping archive member, a trapping member of `libffi.a`, a `libjvm.a` of
the server variant, a `bin/java` that is not the launcher, a link with no
`DT_HASH` and a link that exports no name are each refused. Then four
more:

- `libffi.sh`, the pinned libffi built by `nonos-cc` under WORK and its
  members checked by `tools/nonos-native-check objects`;
- `test/memory.sh`, the commit of patch 0004 (`nonosMemory_linux.cpp`, taken
  from the series) linked with the memory calls of the NONOS C library
  (`__nonos_mmap` of `map.c`, `__nonos_mprotect` of `protect.c`) over a
  stand-in kernel that maps and changes protection with the host and
  refuses as NONOS does: a commit inside one reservation, across two, over
  a page kept by an uncommit, and for execution, and the commit and
  uncommit of upstream, a fixed mapping over the reservation;
- `test/options.sh`, `vm.options` given to `jlink` of the boot JDK as
  `image.sh` gives it, and each option read back by the VM of that image
  with its origin `{jimage}`;
- `test/hotspot.sh`, the pinned HotSpot sources with the series: each file
  patches 0010 and 0011 change, and each file that includes
  `safefetch.hpp`, `guardedMemory.hpp` or `oopStorage.inline.hpp` or reads
  `USE_POLL_BIT_ONLY` or `os::uses_stack_guard_pages`, parsed by g++ with
  the defines of a Zero build; and the programs of `test/hotspot/`, built
  on the patched headers: SafeFetch reads nothing, no stack guard pages,
  `USE_POLL_BIT_ONLY`, and the guard bytes of `-Xcheck:jni` read directly.
  Each fails with its part of patch 0011 taken back out. OopStorage and the
  code cache are parsed only, as they run only inside a started VM.

These are runs on a Linux host.

## The booted run

`test/java-test.steps` drives `java-test` (`userland/capsule_java_test`, its
runner in `suite/`) with `tools/nonos-drive` on a development image built
with `nonos-capsule-java-test`: `java -version`, `Hello` (`test/Hello.java`,
`test/hello.expected`) and the listed jtreg runs, held to
`test/java-test.expected`, the Linux reference of `suite/host.sh` (75 of 75
pass). `java -version` is to name the OpenJDK 64-Bit Zero VM; neither it nor
Hello has been seen on NONOS yet.

`test/jtreg-tier1.txt` lists the jtreg tier 1 tests of the pinned release
that one VM can run: jtreg starts a VM for each test or a pool of agent VMs,
and NONOS has no `execve`, so the runner of `suite/` loads each listed class
in its one VM and calls `main`. A test that runs a class patched into a
system module (such as `java.base/java.lang.LookupTest`) is left out, as
that needs a VM started with `--patch-module`. A test that names the
compilers is left out too, as the Zero VM has neither C1 nor C2: the rule
`SERVER_VM` of `tools/nonos_java/tier1.py` refuses a test that reads
`vm.compiler1.enabled`, `vm.compiler2.enabled`, `vm.flavor`, `vm.compMode`,
`vm.jvmci` or `vm.graal`, or gives `-Xcomp`, `TieredCompilation`,
`TieredStopAtLevel`, `CompileThreshold`, `CompileCommand` or the WhiteBox
API, and `tools/nonos_java/test_tier1.py` checks it. The 69 tests of the
tier 1 directories that name the compilers are named at the end of the list,
with the count of them that the rule alone leaves out, each marked `+`: for
the pinned release that count is 0, as another rule leaves out each of the
69 as well, so the 73 runs are the same with or without the rule. The rule
keeps such a test out when no other rule does. The list is checked against
the pinned source by `test/host.sh`.

## What the Zero VM does instead

NONOS maps no page both writable and executable (the kernel refuses the
pair, `src/syscall/microkernel/memory/consts.rs`), delivers no fault to a
signal handler (a touch of an unmapped or protected page ends the process),
and maps nothing over a mapped page. The C library serves a fixed mapping
over a mapped range only inside ranges it mapped from one MkMmap range, by
an unmap and a fresh zeroed map (`replace`, `map.c:45`), and answers ENOMEM
for any other. Each place the Zero sources still met one of these, and what
answers it (HotSpot paths under `src/hotspot`):

| Place | Needed | Now |
|---|---|---|
| The code cache (`share/memory/memoryReserver.cpp`) | executable memory | reserved readable and writable for Zero (patch 0010); Zero runs no code from it |
| The fallback linker of `java.lang.foreign` | libffi closures, written code | not built (`--disable-fallback-linker`) |
| libffi static trampolines | a mapping of the library file | not built (`--disable-exec-static-tramp`, `libffi.sh`) |
| `check_pax` (`os/linux/os_linux.cpp`) | an executable probe | skipped for Zero upstream (`#ifndef ZERO`) |
| `SafeFetch32`, `SafeFetchN` (`share/runtime/safefetch.hpp`) | the SIGSEGV handler | read nothing and answer the error value (patch 0011) |
| OopStorage, the JNI handles (`share/gc/shared/oopStorage.cpp`) | `SafeFetch` to find a block | a plain read inside the block; a search of the active blocks for any other address, which `print_containing` (error reports) makes only when the allocation lock is free (patch 0011) |
| `-Xcheck:jni` guard bytes (`share/memory/guardedMemory.hpp`) | `os::is_readable_range` | read directly (patch 0011) |
| Stack guard pages | `mprotect` of stack pages, a fault on touch | `os::uses_stack_guard_pages` is false (patch 0011); `ZeroStack::overflow_check` (`cpu/zero/stack_zero.inline.hpp:32`) compares. No flag turns the zones off: `StackRedPages` is at least 1 and `StackYellowPages` at least 2 |
| Stack banging | a touch below the stack pointer | none: `os::map_stack_shadow_pages` is empty on Linux (`os/linux/os_linux.inline.hpp:53` with patch 0011) |
| The safepoint polling page (`share/runtime/safepointMechanism.cpp:52`) | a page made unreadable | `USE_POLL_BIT_ONLY` (patch 0011): the thread poll word alone |
| Implicit null checks | a fault on a null read | only C2 makes them (`share/opto`), not built; the Zero interpreter compares with null, and no flag is set |
| Commit (`os::pd_commit_memory`) | `mmap(MAP_FIXED)` over the reservation | `mprotect` inside it, which the kernel serves in place (`__nonos_mprotect`, `protect.c:30`, over MkMprotect), then the range zeroed, since a page kept by an uncommit holds what it held (patch 0004). The C library now serves the fixed mapping of upstream too (`test/memory/commit_test.cpp`); patch 0004 stays, and no VM has run either on NONOS |
| Uncommit (`os::pd_uncommit_memory`) | `mmap(MAP_FIXED, PROT_NONE)` | the range is left mapped and is zeroed at the next commit (patch 0004) |
| The guard of the primordial thread stack | `MAP_FIXED` | not reached: no guard pages are made, and the launcher starts the VM on a new thread (`ContinueInNewThread`, `java.base/unix/native/libjli/java_md.c:714`) |
| The performance counters file | a shared mapping of a file | `-XX:+PerfDisableSharedMem` in `vm.options`: kept in memory |

`vm.options` holds one flag, `-XX:+PerfDisableSharedMem`.

## What the Zero VM cannot do

- Compile. There is no JIT: every method is interpreted by the C++
  interpreter all the time, so Java code runs slower than on the server
  VM, which compiles the methods that run often, and start is slower too.
- Call native code through `java.lang.foreign`: the fallback linker is not
  built, and Zero has no other, so a downcall or upcall has no linker to
  make it.
- Look at memory it cannot vouch for: `SafeFetch` answers the error value
  without reading, so error reports, the printing of an address and the
  stack walk of another thread by a profiler show less than on Linux. A bad
  pointer given to `-Xcheck:jni` is read and ends the process instead of
  being reported. The printing of an address that a thread makes while it
  holds the allocation lock of an OopStorage says nothing of that storage.
- Give memory back: an uncommit keeps the pages mapped.
- Run the jtreg tests that need C1 or C2 (above), JFR, or ZGC.

## What NONOS does not answer

Missing, and worked around or degraded:

- `dlopen` and `dlsym`: the static C library answers nothing. Patches 0003
  and 0009 replace every use that reaches the program itself. The JDWP
  agent loads its transport with `dlopen` (`linker_md.c`): not reached.
- `mmap` of a file: private is a copy, shared ENODEV (`map_file.c:53`).
  The image index is read (patch 0006), and the performance counters stay in memory (`vm.options`).
- `AT_EXECFN` and `/proc/self/exe`: the NONOS start code passes neither
  (`userland/nonos_musl/overlay/crt/crt1.c`), so `JAVA_HOME` names the image.
- `/proc` and `/sys`: none. HotSpot reads `/proc/meminfo`, `/proc/cpuinfo`,
  the cgroup files and the transparent huge page settings, and goes on
  without each.
- `fork`, `vfork`, `clone` by number and `execve`: ENOSYS (`sys.c:728`).
  `ProcessBuilder`, jtreg and every tool that starts a second VM need them.
- The ranges the C library keeps, and so serves a fixed mapping over: at
  most 1024 of every protection (`MAP_TABLE_MAX`, `map_table.h:21`), and
  two side by side are not merged. Once the table is full a new
  reservation is mapped but not recorded (`__nonos_map_add`,
  `map_table.c:49`): the commit of patch 0004 is still served, since its
  `mprotect` goes to the kernel whatever the table holds, and a fixed
  mapping over the reservation is refused. A commit in the middle of a
  range adds ranges for the parts on either side, so the table fills
  faster than reservations are made.

## Stages after this one

1. The build on the build runner: `build.sh`, then `check-native.sh`.
2. The booted run of `test/java-test.steps` (`userland/capsule_java_test`).
3. Uncommit that gives frames back: a kernel call that turns a mapped
   range back into a reservation in place.
4. The server VM, which needs executable memory: a kernel decision and a
   design before any code, either a call that turns a written mapping into
   an executable one, or a pair of views of the same frames. HotSpot
   already brackets every write to generated code for macOS on aarch64
   (`ThreadWXEnable`), the place that port would start.
5. aarch64: a boot JDK and configure target for `aarch64-unknown-linux-musl`;
   `tools/nonos-native-check` already reads `svc`.
