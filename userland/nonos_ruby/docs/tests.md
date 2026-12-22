# nonos_ruby: tests and the probe

This page covers the tests run against the build and what the probe of
system calls recorded.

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
  probe and its records follow it (`test/probe_shim.c`), and reads a
  time zone as a copy of the file, not a mapping; this run was before
  both.
- The programs: for x86_64 `ruby` is about 9.1 MB stripped and `miniruby`
  about 5.3 MB, and 65 functions in each trap; for aarch64 about 9.2 MB
  and 5.3 MB, and 62 functions. Every trap lies in a section of the C
  library. The path of the build directory is written into the programs,
  so the exact size follows it.
- `test/calls.rb`: 80 lines, 49 of them `ok`. Five calls were left
  unanswered: `getpriority`, `setpriority`, `chroot`, `pwritev2` and
  `fchmodat2`. Refused were `mmap`, `socket`, `sendmsg`, `bind`, `execve`,
  `link`, `symlink`, `chmod`, `chown`, `setsid`, `mknod`, `tkill` and
  `clock_gettime`. The table in
  [what CRuby asks](gaps.md#what-cruby-asks-that-the-c-library-does-not-answer) says what each comes to.
- `test/btest.sh`: the 2044 bootstrap tests of the release, each a run of
  the probe program. The count that fails is not the same from run to
  run: three runs gave 13, 14 and 15. Ten failed in every run, each named
  in [that table](gaps.md#what-cruby-asks-that-the-c-library-does-not-answer): test_fiber.rb:26, test_thread.rb:38, :52, :406 and
  :412, test_ractor.rb:725, :1452 and :2514, test_literal.rb:70 and :71.
  Three to six of the tests at test_io.rb:90 failed besides: they race a
  thread against a blocked write. In one run, on a loaded machine,
  test_yjit_30k_methods.rb:3 passed the 60 second limit of the runner;
  run by itself it ends in time. No call was left unanswered; refused
  were `mmap`, `mprotect`, `mremap`, `execve`, `tkill` and
  `clock_gettime`.
