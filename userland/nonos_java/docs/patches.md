# nonos_java: patches, Linux calls and checks

This page covers the patch series over the pinned source, the Linux calls
HotSpot and the JDK make by number, and the checks run on the host and on a
build.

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
