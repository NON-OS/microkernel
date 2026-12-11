# nonos_java: OpenJDK HotSpot on the NONOS C library

The recipe for OpenJDK 25.0.5+8 (`tools/nonos_java/pins.py`) as a static
JDK for NONOS on x86_64: HotSpot, the server variant, and the native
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
  patch 0003 in a static PIE, and `check-native.sh` on a made build tree.
- Not built from this tree. The JDK build is long (HotSpot alone is over a
  thousand C++ files) and is made on the build runner with `build.sh`.
- Not run on NONOS. As built, HotSpot is predicted to stop at start: it
  writes machine code and then runs it, and NONOS maps no memory that is
  both (see "What NONOS does not answer").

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
   JDK and zlib into `target/src-cache` (`NONOS_SRC_CACHE`), refuses each
   unless its sha256 is the pinned one, and unpacks them. The source is the
   Debian orig tarball of openjdk-25 from deb.debian.org, held to the
   sha256 of `openjdk-25_25.0.5+8-1.dsc`; the boot JDK is the 25.0.2 build
   from download.java.net, which compiles the Java code and runs `jmod` and
   `jlink` on the build machine and is not part of the result; zlib 1.3.1
   is the release `userland/nonos_cpython/build.sh` pins, put in place
   because the Debian tarball leaves out the copy OpenJDK carries
   (`tools/nonos_java/bundled_zlib.py`).
2. A copy of the source takes `patches/*.patch` with no fuzz, then zlib.
3. OpenJDK configure with `configure.args`, one argument a line:
   `--openjdk-target=x86_64-unknown-linux-musl`,
   `--with-toolchain-type=clang`, the libc++ sysroot of `nonos_libcxx`,
   `CC` and `CXX` set to `nonos-cc` and `nonos-c++`, the host clang as
   `BUILD_CC` and `BUILD_CXX`, `--with-jvm-variants=server`,
   `--enable-headless-only`, `--with-debug-level=release`,
   `--with-native-debug-symbols=none`, `--with-stdc++lib=static`,
   `--with-zlib=bundled`, the desktop libraries named bundled so configure
   does not ask the build machine for them, `--disable-cds-archive`,
   `--disable-generate-classlist`, `--disable-javac-server` and the version
   and vendor strings.
4. `make hotspot-static-libs`: `libjvm.a`, the static JDK configuration
   of OpenJDK: HotSpot as an archive, never a shared object.
5. `make <module>-static-libs` for each of `NATIVE_MODULES`.
6. `make static-launcher-only`: `nonos-c++` links the launcher, `libjvm.a`
   and the native archives, all of each (`--whole-archive`), into
   `build/support/static-native/launcher/java`.
7. `make java copy gendata`: the classes and data files of every module.
8. `image.sh`: one jmod for each module and `jlink` of the boot JDK make
   `target/nonos_java/jdk` (`lib/modules`, `conf`, `legal`, `release`), and
   the static launcher is installed as `jdk/bin/java`. The image targets of
   OpenJDK are not used: they link every native library as a shared object.
9. `check-native.sh`, below. A build that fails it is refused.

## What is built

HotSpot is the server variant, with the features configure selects for it
on x86_64: the template interpreter, C1 and C2, the Serial, Parallel, G1,
Shenandoah, Z and Epsilon collectors, JFR, JVMTI and the management
services. It is not Zero: HotSpot proper compiles against the NONOS C
library, so nothing calls for the interpreter-only variant at build time.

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
| `0004-os-linux-without-a-linux-kernel` | `getcpu` by `syscall()` in place of a jump into the vsyscall page; `<elf.h>` for `<linux/elf-em.h>`; the path of the program from `AT_EXECFN` or `JAVA_HOME` in place of `dladdr` |
| `0005-block-size-ioctl-from-the-c-library` | `BLKGETSIZE64` from `<sys/mount.h>`: the sysroot has no kernel headers |
| `0006-jimage-without-mapping-a-file` | `lib/modules` is read into anonymous memory when `mmap` of a file answers ENODEV |
| `0007-static-libraries-without-partial-linking` | a static library is an archive of its objects: `nonos-c++` has no relocatable link |
| `0008-upcall-thread-detach-by-a-thread-key` | a pthread key in place of a `thread_local` with a destructor, which needs `__cxa_thread_atexit_impl` |
| `0009-natives-without-dlsym` | the launcher and libnio name VM and C library functions outright; libjimage asks the VM for `ZIP_InflateFully` |

## Linux calls HotSpot and the JDK make by number

Each is a call of `syscall()` of the C library, which on NONOS is
`__nonos_syscall` (`userland/nonos_musl/overlay/src/nonos/sys.c`), so each is
answered there or refused with the errno a Linux kernel built without the
feature gives. No object traps into the kernel itself: `check-native.sh`
refuses one.

| Where | Call | NONOS C library |
|---|---|---|
| `os_linux.cpp` `os::Linux::gettid` | `gettid` | answered (`sys.c:718`) |
| `os_linux.cpp` `sched_getcpu_syscall` | `getcpu` (patch 0004) | answered, processor 0 (`sys.c:821`) |
| `os_linux.cpp` `numa_syscall_check` | `get_mempolicy` | no case: ENOSYS (`sys.c:830`), NUMA support stays off |
| `waitBarrier_linux.cpp` | `futex` | answered (`sys.c:775`) |
| `systemMemoryBarrier_linux.cpp` | `membarrier` | ENOSYS (`sys.c:822`); the VM goes on without it |
| `gc/z/zSyscall_linux.cpp` | `memfd_create`, `fallocate`, `get_mempolicy` | `memfd_create` and `get_mempolicy` have no case: ENOSYS. Z backs its heap with a memory file and cannot start |
| `UnixNativeDispatcher.c` `fstatat_wrapper` | `newfstatat` | answered; not reached once `fstatat` is named outright (patch 0009) |

The C library answers by name, among the rest: `sysinfo` (`sys.c:792`),
from which `sysconf(_SC_PHYS_PAGES)` sizes the heap; `epoll`, `sendfile`
and `copy_file_range`. With no case and so ENOSYS: `inotify_init` and
`inotify_add_watch` (the file `WatchService`), `eventfd` (the wakeup of the
epoll `Selector`), `mincore` (HotSpot reads a failure on the primordial
stack as a page not mapped), and `fgetxattr` and the other attribute calls,
where a Linux kernel with a file system without attributes answers
EOPNOTSUPP instead.

## Checks

`check-native.sh [out [arch]]` checks a finished build on the build
machine with `tools/nonos-native-check`, without running it:

1. `objects`: no member of `libjvm.a`, no member of the static archive of
   any native library and no launcher object traps into the kernel itself;
2. `program`: the static launcher is a static PIE with no loader and
   relative relocations alone, and every function in it that traps is,
   instruction for instruction, the function of that name in the NONOS C
   library; the check first proves on a trapping fixture that it sees one;
3. `jdk/bin/java` is that launcher, with a `DT_HASH` table and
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
trapping archive member, a `bin/java` that is not the launcher, a link with
no `DT_HASH` and a link that exports no name are each refused. These are
runs on a Linux host.

## The booted run

`test/java-test.steps` drives `java -version` and `Hello` (`test/Hello.java`,
`test/hello.expected`) with `tools/nonos-drive`, on a development image
whose capsule carries the image. That capsule is not part of this change.

`test/jtreg-tier1.txt` lists the jtreg tier 1 tests of the pinned release
that one VM can run: jtreg starts a VM for each test or a pool of agent VMs,
and NONOS has no `execve`, so the runner that comes with the capsule loads
each listed class in its one VM and calls `main`. A test that runs a class
patched into a system module (such as `java.base/java.lang.LookupTest`) is
left out, as that needs a VM started with `--patch-module`. The rules that
pick a test are in `tools/nonos_java/tier1.py`; the list is checked against the
pinned source by `test/host.sh`.

## What NONOS does not answer

Stops the VM:

- Memory that is written and then executed. HotSpot generates its
  interpreter, its stubs and all compiled code at run time. The kernel maps
  no page writable and executable, and the C library changes the
  protection of no mapped page (`do_mprotect`, `sys.c:134`, serves only a
  range mapped `PROT_NONE`).
- A fault delivered as a signal. HotSpot sets handlers for SIGSEGV, SIGBUS,
  SIGFPE and SIGILL and takes faults on purpose: `SafeFetch`, implicit null
  checks, the safepoint poll page, stack guard pages.
- Reserve, then commit. HotSpot reserves the heap, the code cache and the
  class space with `mmap(PROT_NONE)` and commits and uncommits pieces with
  `mmap(MAP_FIXED)` over the reservation (`os::pd_commit_memory`,
  `os::pd_uncommit_memory`). The C library refuses a fixed mapping over
  mapped memory with EEXIST (`do_mmap`, `sys.c:109`). It does serve
  `mprotect` on a `PROT_NONE` range, so commit by `mprotect` is a port of
  `os_linux.cpp`, not a missing call.

Missing, and worked around or degraded:

- `dlopen` and `dlsym`: the static C library answers nothing. Patches 0003
  and 0009 replace every use that reaches the program itself. The JDWP
  agent loads its transport with `dlopen` (`linker_md.c`): not reached.
- `mmap` of a file: ENODEV (`sys.c:117`). The image index is read instead
  (patch 0006), and the VM goes on without its shared performance counters
  file (`hsperfdata`).
- `AT_EXECFN` and `/proc/self/exe`: the NONOS start code passes neither
  (`userland/nonos_musl/overlay/crt/crt1.c`), so `JAVA_HOME` names the image.
- `/proc` and `/sys`: none. HotSpot reads `/proc/meminfo`, `/proc/cpuinfo`,
  the cgroup files and the transparent huge page settings, and goes on
  without each.
- `fork`, `vfork`, `clone` by number and `execve`: ENOSYS (`sys.c:828`).
  `ProcessBuilder`, jtreg and every tool that starts a second VM need them.

## Stages after this one

1. The build on the build runner: `build.sh`, then `check-native.sh`.
2. Executable memory, a kernel decision and a design before any code:
   either a call that turns a written mapping into an executable one, or a
   pair of views of the same frames, one writable and one executable.
   HotSpot already brackets every write to generated code for macOS on
   aarch64 (`ThreadWXEnable`), the place a NONOS port would start. Without
   either, only the Zero variant can run: `--with-jvm-variants=zero`, with
   libffi built for NONOS as `userland/nonos_cpython/build.sh` builds it.
3. Faults to a handler, or a VM that takes none: explicit null checks, a
   safepoint poll that reads a flag, stack overflow checks by comparison.
4. `os_linux.cpp` memory on what the C library serves: commit and uncommit
   by `mprotect` inside the `PROT_NONE` reservation.
5. A capsule that packs `jdk/`, `hello.jar` and the tier 1 runner, for
   `test/java-test.steps` and the listed tests.
6. aarch64: a boot JDK and configure target for `aarch64-unknown-linux-musl`;
   `tools/nonos-native-check` already reads `svc`.
