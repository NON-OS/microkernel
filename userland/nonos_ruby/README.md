# nonos_ruby: CRuby for NONOS

CRuby 4.0.9 (`tools/nonos_ruby/pins.py`) built as native NONOS programs on
the NONOS C library (`userland/nonos_musl`): a static `miniruby` and a
static `ruby` with its extension libraries and encodings linked in, each
the same static PIE a C program is. Nothing here runs under the Linux
personality. This page is for someone building or changing the port; it
states what was built and what was run on the build machine. Neither
program has run on a booted NONOS.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_ruby/build.sh target/nonos_ruby
```

For aarch64, each step takes the machine, and each output has a directory
of its own:

```
userland/nonos_musl/build.sh target/nonos_musl-aarch64 aarch64
NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_ruby/build.sh target/nonos_ruby-aarch64 aarch64
```

`build.sh` does these steps:

1. `python3 -m nonos_ruby` (run in `tools/`) fetches
   `ruby-4.0.9.tar.xz` from cache.ruby-lang.org into `target/src-cache`
   (`NONOS_SRC_CACHE`), refuses it unless its sha256 is the pinned one,
   the value `pub/ruby/index.txt` on that host gives, and unpacks it under
   `target/ruby`.
2. Cross-compiling CRuby needs a ruby of the same release on the build
   machine. `HOST_RUBY` names one; otherwise `build.sh` builds it once
   from the same unpacked source into `target/ruby/host`. The release
   tarball carries its generated files, so that build needs no other ruby
   (`--with-baseruby=no`): no ruby from the distribution of the build machine
   is used.
3. The source is copied to `$OUT/src` and `patches/*.patch` are applied
   there with no fuzz.
4. `$OUT/nonos-ruby-cc` is written from `nonos-ruby-cc.in`, and CRuby is
   configured for `<arch>-unknown-linux-musl` with it as the compiler,
   `config.site` as the answers configure cannot find by running a
   program, the extension libraries of `ext.list`, and
   `--disable-shared --with-static-linked-ext --disable-dln
   --disable-yjit --disable-zjit`.
5. `make`, `make miniruby` and `make install DESTDIR=$OUT/install` run; the
   stripped programs are `$OUT/bin/ruby` and `$OUT/bin/miniruby`, and the
   library is under `$OUT/install/usr/lib/ruby/4.0.0`.

## How it stays native

CRuby is C. Every call it makes for the system goes to the C library, and
the NONOS C library sends each one to `__nonos_syscall`
(`userland/nonos_musl/overlay/src/nonos/sys.c`), which answers it from
NONOS calls and services or refuses it with a fixed errno.

`nonos-ruby-cc` is `nonos-cc` with a check at each link. Before anything
is linked it disassembles what the link takes in besides the C library:

- each object and archive named on the line or inside a `-Wl,` option;
- the archive each `-l` name stands for, looked for as the linker looks:
  in the directory of the C library first, then in each `-L` directory.
  The interpreter itself comes to the link of `ruby` this way
  (`-lruby-static`);
- each source file named on the line, which it compiles to an object
  first, and that object is what is linked.

A file that holds a trap of its own (`syscall` on x86_64, `svc` on
aarch64) stops the link, and so does a line the check cannot read (`-x`, a
source on standard input, an `@file` of arguments). The check reads the
instructions the disassembler names in the code sections; a trap written
as data bytes is not seen. The build made no file that was refused.

For a link that names its program the linker also writes its map beside it
(`ruby.map`, `miniruby.map`). `test/run.sh` reads there which file every
section came from and holds each trap in the two programs to a section
taken from the C library or its start files.

The JIT compilers, which write machine code at run time, are not built.

## What is configured out, and why

| Part | On NONOS | Where |
|---|---|---|
| `Kernel#fork`, `Process.daemon` | `NotImplementedError`: the C library answers fork ENOSYS | `config.site` |
| `Kernel#system`, `spawn`, backquotes, `IO.popen` | not claimed. Built without fork, CRuby hands the command line to `system()` and `popen()` of the C library, which need `/bin/sh` and ProcessSpawn (`userland/nonos_musl/README.md`), and that path of CRuby does not report what the command did: over the probe, where no command can run, `system` returns true with `$?` 0 and `spawn` returns nil (`test/calls.expected`) | CRuby `process.c`, `io.c` |
| `Kernel#exec` | `Errno::ENOSYS` from execve | the C library |
| M:N threads (`RUBY_MN_THREADS`) | not built: they reserve stacks 512 MiB at a time with `mmap(PROT_NONE)`, and the kernel maps every page of a mapping as it makes it (`src/syscall/microkernel/memory/va/map_fresh.rs`); every Ruby thread is a thread of the C library, and the timer thread waits with poll | `config.site` |
| loading a `.so` (`require` of a shared object) | not built: no dynamic loader | `--disable-dln` |
| fiber stacks | the pool is mapped PROT_NONE and each stack opened, since the C library changes protection only inside such a range | `patches/fiber-guard-pages.patch` |
| `GC.compact`, `GC.auto_compact=` | `NotImplementedError`: the read barrier of compaction needs the fault on a protected page delivered to a `SIGSEGV` handler, and NONOS delivers none; MkMprotect now changes the protection itself | `patches/gc-no-compaction.patch` |
| source files | read into memory, not mapped. The patch was written while the C library mapped no file; it now maps a private one as a copy (`userland/nonos_musl/overlay/src/nonos/map_file.c`), and whether prism still needs the patch waits on a booted run | `patches/prism-read-source.patch` |
| the stack of the main thread | its limit is taken from where main runs and `RLIMIT_STACK`. The patch is a leftover: it was written while `pthread_getattr_np` measured the main thread as one page, and the C library now answers it with the stack the kernel maps (`userland/nonos_musl/overlay/src/thread/pthread_getattr_np.c`); dropping it waits on a booted run | `patches/main-stack-limit.patch` |
| the timer thread | wakes through a pipe: the C library has no eventfd | `config.site` |
| openssl, psych, zlib, pty | not built: they need OpenSSL, libyaml, zlib and forkpty | `ext.list` |
| YJIT, ZJIT | not built | `build.sh` |
| the SIMD scanners of `json` | not built: they ask `__builtin_cpu_supports`, which needs `__cpu_model` of compiler-rt, and the builtins archive of NONOS has no `cpu_model`; JSON output is the same, only slower | `JSON_DISABLE_SIMD` in `build.sh` |

Without zlib, RubyGems cannot unpack a gem, and without psych there is no
YAML.

## Tests

`test/run.sh [out [arch]]` checks, on the build machine (the first two
only for x86_64, since nothing here runs an aarch64 program):

- `test/smoke.rb` (17 checks: integers, strings and encodings, a file and
  a directory under /tmp, threads, fibers, clocks, a pipe, random bytes, a
  signal the process raises at itself, the collector, and the stringio,
  json, digest, date, ripper and socket libraries) run by the ruby of the
  build machine prints `test/smoke.expected`;
- the objects of the NONOS ruby, linked again over the probe C library
  (`test/probe.sh`), print the same. The probe C library is the pinned
  musl with the seam of the NONOS one: its calls go to `__nonos_syscall`,
  here `test/probe_shim.c`, which forwards to the host only the calls the
  NONOS C library has a case for. Where the C library answers a call by
  itself, with no NONOS service, the probe gives the same answer: no fork
  or exec, no shared or executable file mapping, mprotect only inside a range mapped PROT_NONE
  as the library answered it before MkMprotect (`test/probe_memory.h`), no signal to another thread, no clock of CPU
  time, and the fixed answers of `fd.c`, `sock.c`, `unix.c` and `sys.c`
  (`test/probe_fixed.h`): no links, no owners, no fifo or device nodes,
  the modes a file can take, the socket families, no name and no
  descriptor passing for a Unix-domain socket, one user, no sessions or
  process groups. What a NONOS service or a descriptor answers (the
  store, the network, a pipe, `fcntl`, `ioctl`, a socket option, a file
  lock) is not modelled: those calls reach the host. The calls with no
  case must be those in `test/unanswered.expected`, the refused ones
  those in `test/refused.expected`;
- `Process.respond_to?(:fork)` is false, and miniruby over the probe
  prints 42 for `puts 6 * 7`;
- `test/calls.rb`, one line for each call of the system a Ruby program
  can ask for (files, directories, processes, clocks, pipes, sockets,
  users, threads, signals, memory, commands), each `ok` or the class of
  the error raised, prints `test/calls.expected` over the probe, and the
  calls it leaves unanswered and has refused are those in
  `test/calls-unanswered.expected` and `test/calls-refused.expected`;
- the built `config.h` defines none of what `config.site` configures
  out (`HAVE_SYS_EPOLL_H`, `HAVE_FORK`, `HAVE_WORKING_FORK`, `HAVE_VFORK`,
  `HAVE_DAEMON`, `HAVE_DLOPEN`, `HAVE_EVENTFD`);
- `ruby` and `miniruby` are static PIEs with no loader and only relative
  relocations, and every trap in them lies in a section the linker map
  gives to the C library or its start files;
- `test/trap.c`, which traps by itself, is refused by `nonos-ruby-cc` as
  an object, as a source, in an archive reached through `-l` and in one
  named inside `-Wl,`, and nothing is linked; a link line with `-x` is
  refused.

`test/btest.sh [out]` runs the bootstrap tests of the release
(`bootstraptest/`) for x86_64: the ruby of the build machine runs the
upstream runner, which starts the probe program once for each test, and
the script prints how many failed, which, and the calls the whole run
left unanswered or had refused.

`tools/nonos_ruby/test_ruby.py` checks the pin and the unpack.

The probe is a prediction. It shows which calls CRuby asks and that the
answers of a Linux kernel to the forwarded ones carry the smoke checks. It
does not show what the NONOS services answer: the store, the network and
the kernel are not in it. The probe host ran as root, and `/tmp` on it is
a Linux file system.

## What the probe recorded

On an x86-64 Linux build machine (clang 18.1.3, musl 1.2.6 as
`userland/nonos_musl/build.sh` pins it):

- `test/run.sh`: smoke.rb 17 of 17 on the host and over the probe. No
  call was left unanswered. Two were refused: `mmap`, musl mapping
  `/etc/localtime` for the time zone (`__map_file`), after which local
  time is UTC; and `clock_gettime` for the CPU time of the process, which
  the collector asks for its own timing before it falls back to
  `getrusage`. The C library now answers the CPU-time clocks, and the
  probe and its records follow it (`test/probe_shim.c`); this run was
  before that.
- The programs: for x86_64 `ruby` is about 9.1 MB stripped and `miniruby`
  about 5.3 MB, and 65 functions in each trap; for aarch64 about 9.2 MB
  and 5.3 MB, and 62 functions. Every trap lies in a section of the C
  library. The path of the build directory is written into the programs,
  so the exact size follows it.
- `test/calls.rb`: 80 lines, 49 of them `ok`. Five calls were left
  unanswered: `getpriority`, `setpriority`, `chroot`, `pwritev2` and
  `fchmodat2`. Refused were `mmap`, `socket`, `sendmsg`, `bind`, `execve`,
  `link`, `symlink`, `chmod`, `chown`, `setsid`, `mknod`, `tkill` and
  `clock_gettime`. The table below says what each comes to.
- `test/btest.sh`: the 2044 bootstrap tests of the release, each a run of
  the probe program. The count that fails is not the same from run to
  run: three runs gave 13, 14 and 15. Ten failed in every run, each named
  in the table below: test_fiber.rb:26, test_thread.rb:38, :52, :406 and
  :412, test_ractor.rb:725, :1452 and :2514, test_literal.rb:70 and :71.
  Three to six of the tests at test_io.rb:90 failed besides: they race a
  thread against a blocked write. In one run, on a loaded machine,
  test_yjit_30k_methods.rb:3 passed the 60 second limit of the runner;
  run by itself it ends in time. No call was left unanswered; refused
  were `mmap`, `mprotect`, `mremap`, `execve`, `tkill` and
  `clock_gettime`.

## What CRuby asks that the C library does not answer

Each row is a call or a property CRuby 4.0.9 uses, what the NONOS C
library does today (`userland/nonos_musl/overlay/src/nonos/sys.c` unless
another file is named), and what follows for a Ruby program.

| Asked | Answer today | What follows |
|---|---|---|
| `eventfd2` | no case: ENOSYS | configured out: the timer thread uses a pipe |
| `getpriority`, `setpriority` | no case: ENOSYS | `Process.getpriority` and `Process.setpriority` raise Errno::ENOSYS |
| `chroot` | no case: ENOSYS | `Dir.chroot` raises Errno::ENOSYS |
| `pwritev2` | no case: ENOSYS | musl asks it first for every `pwrite` and then asks `pwrite`, which is answered: `IO#pwrite` works, one refused call each |
| `fchmodat2` | no case: ENOSYS | musl asks it first for `File.lchmod` and falls back to `fchmodat` through `/proc/self/fd`, which the probe host answers; what NONOS answers there was not seen |
| `link`, `symlink` | EPERM (`fd.c`): the store has no links; `readlink` of a name that is there is EINVAL | `File.link` and `File.symlink` raise Errno::EPERM, `File.readlink` raises Errno::EINVAL |
| `chown`, `lchown`, `fchown` | taken (`chown.c`) when the owner and group are the ones the file has, or -1; else EPERM | `File.chown(nil, nil, path)` works, `File.chown(0, nil, path)` raises Errno::EPERM |
| `chmod`, `fchmod` | taken (`fd.c`) for any of the nine permission bits that leave the owner read on a file, or read, write and search on a directory; else EPERM | `File.chmod(0o600, file)` works, `File.chmod(0o200, file)` raises Errno::EPERM |
| `mknod` | EPERM (`fd.c`) | `File.mkfifo` raises Errno::EPERM |
| `bind`, `connect`, `listen`, `accept` on a Unix-domain socket | EOPNOTSUPP (`unix.c`): such a socket has no name, there is `socketpair` only | `UNIXServer.new` and `UNIXSocket.new` raise (Ruby names the class Errno::ENOTSUP); `UNIXSocket.pair` works |
| `sendmsg` with ancillary data on a Unix-domain socket | EOPNOTSUPP (`unix.c`) | `UNIXSocket#send_io` raises: no descriptor passes from one socket end to the other |
| `socket` of a family other than AF_INET and AF_UNIX | EAFNOSUPPORT (`sock.c`) | `Socket.getifaddrs` raises Errno::EAFNOSUPPORT (musl asks a netlink socket); there is no IPv6 socket |
| `setsid`, `setpgid`, `setuid` and the calls like it | EPERM; `getuid` and `getgid` are 1000, `getppid` is 0 | `Process.setsid` raises Errno::EPERM. `Process::Sys.setuid` raised Errno::EAGAIN over the probe: musl first signals every other thread, which `tkill` refuses |
| `mmap` of a file, shared or executable | ENODEV; a private one is a copy. `<unistd.h>` defines `_POSIX_MAPPED_FILES` | `patches/prism-read-source.patch`; `IO::Buffer.map` of a file without `PRIVATE` raises; musl loads no time zone file |
| `mprotect` of a mapped page | served by MkMprotect, which changes the page in place ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")); EACCES where execute is gained outside a range the C library mapped PROT_NONE, where write is asked of a page that runs, and on the RELRO span ([`protect_rule.rs:87`](../../src/syscall/microkernel/memory/protect_rule.rs#L87 "page_refusal")) | `patches/fiber-guard-pages.patch`, `patches/gc-no-compaction.patch`, written when this call was ENOSYS |
| more ranges mapped than the table of the C library holds | the probe (`test/probe_memory.h`, `NONE_MAX`) models the earlier table of 256 ranges mapped PROT_NONE; the C library now keeps 1024 ranges of every protection (`MAP_TABLE_MAX`, `userland/nonos_musl/overlay/src/nonos/map_table.h`), a thread or fiber stack taking two once its guard is set. Further ranges are not recorded: `mprotect` in them goes to MkMprotect all the same ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")), and MAP_FIXED over them is refused. The counts in this row were measured over the probe, with the earlier table | each fiber stack keeps one range for its guard page. CRuby takes the stacks of its pool in steps that double, up to 128 at a time, and the step that would pass the table fails whole: over the probe, with 128 fibers resumed and alive, the resume of the next one raises FiberError (`can't allocate fiber stack`). `Fiber.new` by itself takes no stack: 300 of them, never resumed, are made (bootstrap test_fiber.rb:26) |
| the guard range of a thread stack | each live thread holds entries of that table. The exit of a detached thread (`overlay/src/thread/x86_64/__unmapself.s`) now takes them out before it unmaps the stack (`__nonos_map_forget`); the probe still models the earlier library, which left them in, and the counts in this row were measured over it | CRuby starts every thread detached. Once the table is full, the `mprotect` of the stack by `pthread_create` is still served by MkMprotect ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")). The library the probe models answered it ENOSYS, which musl ignores, and the new thread ran on a stack it could not write: over the probe a program that keeps about 220 threads alive at once faults, and one that three times starts 100 threads and joins them faults in the third round; 400 threads started and joined one after another, and 300 rounds of two, run to the end (bootstrap test_thread.rb:38, :52 and :412, test_ractor.rb:1452 and :2514) |
| `tkill` of another thread (`pthread_kill`) | taken as the call the thread is in returns | CRuby interrupts a thread blocked in a call with a signal. A futex wait or sleep ends with EINTR; a thread blocked in a read or write is not interrupted by `Thread#kill`, `Timeout` or a trapped signal until the call returns (`test/calls.rb`; bootstrap test_io.rb:90). Not yet confirmed by a booted run |
| `mremap` | ENOSYS | realloc in musl copies. `pthread_getattr_np` no longer probes with it: the main thread gets the stack the kernel maps, and `patches/main-stack-limit.patch` is a leftover of the earlier probe |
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
  refuses a larger `ruby-test`. A pack of the same files, made on the
  build machine with the Ruby files of a Linux build of this release, is
  6,074,258 bytes; with the 9,149,640 bytes of the stripped x86_64 `ruby`
  the program is predicted near 15.3 MB.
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

- No run on a booted NONOS. `ruby-test` has not been built, and the Linux
  reference (`suite/host.sh`) has not been written.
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
