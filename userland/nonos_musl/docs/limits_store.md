# nonos_musl: known limits of the store, pipes, locks and poll, and the tests

This page lists the rest of the known limits, from the file store to socket options, and then the tests that hold the library.

- The store forgets a file the moment its name is unlinked, closing every
  handle on it. A file this process has open is instead moved to a hidden
  name in its directory (`.nonos-unlinked.<pid>.<n>`), which listings leave
  out and the last close removes, so it stays readable and writable as
  POSIX keeps it. That holds within the process only: another program with
  the file open loses it at that last close. A process that ends with such
  a file open leaves it behind, and the next listing of that directory
  removes it once the process is gone. rmdir of a directory that holds
  nothing but such hidden names removes it, as Linux does once its files
  are unlinked: the move of this process up to the parent directory to wait
  out their last close, and a gone process are removed. A hidden name of
  another live process keeps the directory (ENOTEMPTY).
- rename replaces what the new name held in one RENAME, which the store
  makes as rename(2) does (vfs: rename as rename(2) does, merged to main
  after 551bbd3470), so no reader finds the name missing. Two replaces
  take two steps: a file this process has open is first moved to its
  hidden name, so it stays open, and a directory holding only such names
  is cleared first. A store older than that refuses a taken name (EEXIST),
  and the name is then taken away first in the same way. What is open
  under the old name, or under a renamed directory, follows it.
- /dev/tty is the Terminal the standard streams of the process are on, read
  as stdin and written as stdout; a process with none gets ENXIO. Other
  names under /dev, but /dev/null, are not devices.
- A read of a regular file returns all that was asked for unless the file
  ends first, in as many 64 KiB READs as it takes.
- UDP: the service puts the sender of each datagram (IPv4 and port) ahead of
  it; a read returns the payload alone, cut to the buffer as UDP cuts it
  (MSG_TRUNC gives the whole length), and recvfrom names the sender. A
  connected socket drops datagrams from anyone but its peer. The service
  sends only to where CONNECT points the socket, so sendto points it at
  its address for one datagram and back at the peer after, under the
  the lock of the socket; a socket with no peer keeps none (send is EDESTADDRREQ).
  sendmsg and recvmsg move one datagram whatever the iovecs.
- Advisory locks are kept by the process that takes them: the store keeps
  none and no service holds them across processes. Within a process they
  behave as on Linux (record locks never conflict with the process
  and go with any close of the file; OFD and flock locks conflict between
  descriptions and wait), so SQLite, which coordinates its connections in
  one process over the record locks, works. A lock held by another process
  is not seen: two programs writing one file must agree on it some other
  way.
- A pipe or socketpair lives in the process that made it. Nothing passes
  one to another program; a spawned child stdin and stdout are the
  kernel MkProcInput and MkProcOutput instead. A pipe holds 64 KiB, and
  F_SETPIPE_SZ sets it smaller (to a power of two pages, as Linux rounds,
  EBUSY below what it holds) or back up to 64 KiB; past that is EPERM, as
  Linux answers past pipe-max-size without CAP_SYS_RESOURCE.
- The listing of a directory descriptor is read at open. lseek to 0 (rewinddir)
  reads it afresh, so later changes show, as on Linux; lseek to a position
  getdents gave in d_off (seekdir) goes back there; any other is EINVAL.
- open with O_PATH keeps only O_DIRECTORY, O_NOFOLLOW and O_CLOEXEC, as Linux does, and
  is a read-only open of what the path names (`userland/nonos_musl/overlay/src/nonos/fd.c`, do_open): it serves fstat,
  fchdir and the *at calls, as the Zig std uses it for each directory it does not list;
  unlike Linux, a read or getdents on it is not refused.
- poll and select wait on pipes, socketpairs and files exactly, waking the
  moment another thread changes them. Where net.sockets serves WATCH and
  ARM (branch net-sockets-readiness-serve, not merged at
  551bbd3470), a poll that has to wait on sockets has the service ring its
  thread and sleeps in the inbox of the thread (MkIpcRecvFrom); a pipe
  change is sent there too (MkIpcSendToPid), and until such a send has been
  seen to work, as a capsule held to a peer list is refused it, the wait
  also looks again every 5 ms (`POLL_SLICE_MS`). The contents of the doorbell are never trusted: it prompts ARM(0), whose reply comes from the
  service and also hands back what a doorbell lost to a call carried. The
  service rings one thread per socket, so a second thread polling the same
  socket at once looks again on the slice. The console, the output of a child,
  and every socket under a service with no WATCH (asked once per process)
  announce nothing, and a poll watching them looks again every 5 ms. To
  see that input has come, a
  check takes it: the bytes of stdin, a datagram, a connection waiting on a
  listener. The library keeps it for the next read or accept, so nothing is
  lost.
- Socket options net.sockets has no counterpart for (TCP_NODELAY,
  SO_KEEPALIVE, SO_RCVBUF, SO_SNDBUF, IP_TOS, IP_TTL and the rest of
  `recorded_opts` in sock.c) are checked, kept and given back by
  getsockopt, and change nothing on the wire.
- A watchdog thread cannot end the process it is in when its main thread
  spins (no group exit, above), so a test runner cannot stop a test hung there; libc-test
  runner puts tests that start threads on a worker it can end instead
  ([`test/runner.c`](../test/runner.c)).

## Tests

[`test/fake/run.sh`](../test/fake/run.sh) builds fd.c, statx.c, sock.c, pipe.c, unix.c, poll.c, the epoll, eventfd,
hint, memory lock and sysinfo files, pthread_getattr_np.c and crt1.c on the host under AddressSanitizer and
UndefinedBehaviorSanitizer against fake vfs_pool and net.sockets services that can be made
to lie, runs every test, and then takes each fix back out ([`test/fake/reverts.py`](../test/fake/reverts.py)) to show
its test fails without it.
Its last stage ([`test/fake/run_tsan.sh`](../test/fake/run_tsan.sh)) runs the threaded tests under
ThreadSanitizer, those of futex_waitv among them, and takes each race fix
back out to show the race is reported.

Under ThreadSanitizer, run.sh tries each race revert up to TSAN_TRIES
times (40 in the gate). The revert `flags-atomic` shows its race in
about 6 to 8 of 40 single runs, so on a host under heavy load one run
of 40 tries can miss it and report `NOT CAUGHT flags-atomic`; a second
run catches it. Any other NOT CAUGHT line is a real failure.

[`test/check-fetch.sh`](../test/check-fetch.sh) holds `fetch.sh` to its order and its refusal
against hosts made as file: URLs, with no network.

[`test/build-libc-test.sh`](../test/build-libc-test.sh) links libc-test and the tests of NONOS itself (`test/nonos`, first) into one
program, the `libc-test` tool capsule (`userland/capsule_libc_test`); [`test/libc-test.steps`](../test/libc-test.steps) runs it on a
development image with `tools/nonos-drive`, and [`test/main-stack.steps`](../test/main-stack.steps) runs the two stack tests alone.
