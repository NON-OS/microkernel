# nonos_java: the booted run and the Zero VM

This page covers the booted run, what the Zero VM does in place of the work
of a JIT, and what it cannot do.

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
