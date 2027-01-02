# nonos_ruby: unanswered calls and the test capsule

This page covers what CRuby asks that the C library does not answer, the
test capsule, and what is not done here.

## What CRuby asks that the C library does not answer

Each row is a call or a property CRuby 4.0.9 uses, what the NONOS C
library does today (`userland/nonos_musl/overlay/src/nonos/sys.c` unless
another file is named), and what follows for a Ruby program.

| Asked | Answer today | What follows |
|---|---|---|
| `eventfd2` | no case: ENOSYS | configured out: the timer thread uses a pipe |
| `getpriority`, `setpriority` | answered (`prio.c`): the nice value is 0 for this process, its group and its user; `setpriority` keeps 0, and is EACCES to raise and EPERM to lower | `Process.getpriority` gives 0; `Process.setpriority` to any value but 0 raises |
| `chroot` | EPERM, as Linux answers a user | `Dir.chroot` raises Errno::EPERM |
| `pwritev2` | no case: ENOSYS | musl asks it first for every `pwrite` and then asks `pwrite`, which is answered: `IO#pwrite` works, one refused call each |
| `fchmodat2` | no case: ENOSYS | musl asks it first for `File.lchmod` and falls back to `fchmodat` through `/proc/self/fd`, which the probe host answers; what NONOS answers there was not seen |
| `link`, `symlink` | EPERM (`fd.c`): the store has no links; `readlink` of a name that is there is EINVAL | `File.link` and `File.symlink` raise Errno::EPERM, `File.readlink` raises Errno::EINVAL |
| `chown`, `lchown`, `fchown` | taken (`chown.c`) when the owner and group are the ones the file has, or -1; else EPERM | `File.chown(nil, nil, path)` works, `File.chown(0, nil, path)` raises Errno::EPERM |
| `chmod`, `fchmod` | taken (`fd.c`) for any of the nine permission bits that leave the owner read on a file, or read, write and search on a directory; else EPERM | `File.chmod(0o600, file)` works, `File.chmod(0o200, file)` raises Errno::EPERM |
| `mknod` | EPERM (`fd.c`) | `File.mkfifo` raises Errno::EPERM |
| `PATH` in the environment | the terminal exports `HOME` alone, so a program it starts has no `PATH` | the test helpers that look for a program (`EnvUtil.find_executable`, under `assert_no_memory_leak`) split it; ruby-test gives the search path of execvp when there is none (`suite/unit.rb`), on Linux as on NONOS |
| `bind`, `connect`, `listen`, `accept` on a Unix-domain socket | EOPNOTSUPP (`unix.c`): such a socket has no name, there is `socketpair` only | `UNIXServer.new` and `UNIXSocket.new` raise (Ruby names the class Errno::ENOTSUP); `UNIXSocket.pair` works |
| `sendmsg` with ancillary data on a Unix-domain socket | EOPNOTSUPP (`unix.c`) | `UNIXSocket#send_io` raises: no descriptor passes from one socket end to the other |
| `socket` of a family other than AF_INET and AF_UNIX | EAFNOSUPPORT (`sock.c`) | `Socket.getifaddrs` raises Errno::EAFNOSUPPORT (musl asks a netlink socket); there is no IPv6 socket |
| `setsid`, `setpgid`, `setuid` and the calls like it | EPERM; `getuid` and `getgid` are 1000, `getppid` the parent the kernel records | `Process.setsid` raises Errno::EPERM. `Process::Sys.setuid` raised Errno::EAGAIN over the probe: musl first signals every other thread, which `tkill` refuses |
| `mmap` of a file, shared or executable | ENODEV; a private one is a copy. `<unistd.h>` defines `_POSIX_MAPPED_FILES` | `patches/prism-read-source.patch`; `patches/io-buffer-map.patch`: `IO::Buffer.map` of a file with `READONLY` is a private copy, one that writes to the file raises. A time zone is read as a copy, not mapped ([mapping](../../nonos_musl/docs/mapping.md)) |
| `mprotect` of a mapped page | served by MkMprotect, which changes the page in place ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")); EACCES where execute is gained outside a range the C library mapped PROT_NONE, where write is asked of a page that runs, and on the RELRO span ([`protect_rule.rs:87`](../../../src/syscall/microkernel/memory/protect_rule.rs#L87 "page_refusal")) | `patches/fiber-guard-pages.patch`, `patches/gc-no-compaction.patch`, written when this call was ENOSYS |
| more ranges mapped than the table of the C library holds | the probe (`test/probe_memory.h`, `NONE_MAX`) models the earlier table of 256 ranges mapped PROT_NONE; the C library now keeps 1024 ranges of every protection (`MAP_TABLE_MAX`, `userland/nonos_musl/overlay/src/nonos/map_table.h`), a thread or fiber stack taking two once its guard is set. Further ranges are not recorded: `mprotect` in them goes to MkMprotect all the same ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")), and MAP_FIXED over them is refused. The counts in this row were measured over the probe, with the earlier table | each fiber stack keeps one range for its guard page. CRuby takes the stacks of its pool in steps that double, up to 128 at a time, and the step that would pass the table fails whole: over the probe, with 128 fibers resumed and alive, the resume of the next one raises FiberError (`can't allocate fiber stack`). `Fiber.new` by itself takes no stack: 300 of them, never resumed, are made (bootstrap test_fiber.rb:26) |
| the guard range of a thread stack | each live thread holds entries of that table. The exit of a detached thread (`overlay/src/thread/x86_64/__unmapself.s`) now takes them out before it unmaps the stack (`__nonos_map_forget`); the probe still models the earlier library, which left them in, and the counts in this row were measured over it | CRuby starts every thread detached. Once the table is full, the `mprotect` of the stack by `pthread_create` is still served by MkMprotect ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")). The library the probe models answered it ENOSYS, which musl ignores, and the new thread ran on a stack it could not write: over the probe a program that keeps about 220 threads alive at once faults, and one that three times starts 100 threads and joins them faults in the third round; 400 threads started and joined one after another, and 300 rounds of two, run to the end (bootstrap test_thread.rb:38, :52 and :412, test_ractor.rb:1452 and :2514) |
| `tkill` of another thread (`pthread_kill`) | taken as the call the thread is in returns | CRuby interrupts a thread blocked in a call with a signal. A futex wait, a sleep, `poll` and a pipe read or write end with EINTR (`sig_wait.c`), so `Timeout` ends a `readpartial` on a pipe; a thread blocked in a network socket or console read is not interrupted until the call returns (`test/calls.rb`; bootstrap test_io.rb:90). Not yet confirmed by a booted run |
| `mremap` | ENOSYS | realloc in musl copies. `config.site` tells CRuby there is none, so `IO::Buffer#resize` copies too. `pthread_getattr_np` no longer probes with it: the main thread gets the stack the kernel maps, and `patches/main-stack-limit.patch` is a leftover of the earlier probe |
| `fork`, `vfork`, `execve` | ENOSYS | see the table above; over the probe backquotes fail at `execve`, on NONOS they are `posix_spawn` of `/bin/sh` (bootstrap test_literal.rb:70 and :71, test_thread.rb:406, test_ractor.rb:725) |

## The test capsule

`suite/` makes `ruby-test`, the program of the development tool capsule
`userland/capsule_ruby_test`: the NONOS ruby with its tests carried inside.

- `suite/build.sh [out [arch]]`, after `build.sh` with the same `out`,
  writes the carried files as one pack (`tools/nonos_ruby/pack.py`) and
  links `suite/runner.c` and `suite/pack.c` with the objects and libraries
  of `ruby` in the build tree (`suite/ruby-test.mk`), through
  `nonos-ruby-cc`, into `OUT/bin/ruby-test`. The pack holds the Ruby files
  of the installed library but RubyGems and Bundler, the files
  `suite/cases.txt` names, every helper beside the `test/ruby` files, the
  `test/lib` and `tool/lib` of the tree, and the runner. The kernel loads
  no program image over 16 MiB (`ELF_MAX` in
  `src/syscall/microkernel/capsule_load/bounds.rs`), and `suite/build.sh`
  refuses a larger `ruby-test`. Built, it is 15,231,848 bytes on x86_64
  and 15,263,336 on aarch64, of which the pack is 6,077,155 and 6,077,195:
  under the limit by about 1.5 MB.
- On NONOS `suite/runner.c` writes the pack under `/tmp/ruby-test` and
  starts the interpreter on `suite/driver.rb` there. The runner runs every
  case in that one interpreter, since NONOS has no fork and a Ruby program
  here cannot start a ruby: each assertion of the listed bootstrap files,
  evaluated in an object of its own with what it changes put back after it
  (`suite/sandbox.rb`), then each listed `test/ruby` file under the
  `test/unit` of the tree. A bootstrap assertion that needs a process of
  its own, acts on the process or changes a class of the core is skipped
  with its reason (`suite/skips.rb`); under `test/unit` a test that would
  start a process, or that loads a C extension of the test tree, is skipped
  (`suite/no_process.rb`, `suite/tally.rb`). A skip is never counted as a
  pass, and the same cases are skipped on Linux and on NONOS.
- `suite/check.sh [ruby]` checks the runner on Linux over `suite/fixture`:
  each verdict, a timeout of an assertion and of a `test/ruby` file, the
  crash of a case that ends the runner and the resume after it, a core
  constant an assertion removes put back before `test/unit` loads,
  batches, the done mark, a start at case N, a place the runner cannot
  keep; then that
  `suite/unpack.h` writes from `suite/pack.c` what `pack.py` lays out and
  refuses a broken pack. It needs any ruby that runs the runner, not the
  pinned release.
- `suite/host.sh [ruby]` writes the Linux reference: the runner and the
  same files, run by a ruby of the pinned release built for Linux on its
  own library, resumed after a case that ends it, until its summary.
- `test/ruby-test.steps` drives the capsule on a booted image, and
  `python3 -m nonos_libc_compare LINUX NONOS --suite ruby` reads both runs.

## Not done here

- The booted run of 2026-12-15 stopped at case 149 of 1716 with no
  `SUMMARY` ([runtime suites booted](../../../docs/release/0.9.4/runtimes-booted.md#results));
  the Linux reference is [`test/ruby-test.expected`](../test/ruby-test.expected).
- Starting a command from Ruby is not claimed (the table of what is
  configured out says what the probe showed). A `Process.spawn` made on
  `posix_spawn` of the C library, with a real pid and status, is not
  written.
- The upstream test suite (`make test-all`) has not been run against the
  NONOS build, on a boot or over the probe; `ruby-test` carries a part of
  it, chosen in `suite/cases.txt`.
- Nothing here runs an aarch64 program: that build is checked by its
  shape alone.
- The Nix build builds `ruby-test` (`upstream.ruby-test` in
  `tools/nix/capsules.nix`); that derivation has been evaluated, not built.
