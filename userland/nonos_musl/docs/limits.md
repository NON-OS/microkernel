# nonos_musl: known limits, threads, files, sockets, the terminal and spawn

This page lists the first half of the known limits that are not the library to fix: threads, file descriptors, TCP, loopback, IPv4, the terminal settings and posix_spawn.

## Known limits that are not the library to fix

- A file descriptor opened on one thread fails on another while vfs_pool
  keys handles by thread, as it does at 551bbd3470. Each request carries the
  calling the pid of the thread, so it works unchanged once
  vfs/handles-per-process (not yet merged) maps a
  thread to its process. Sockets do the same once
  net-sockets/sockets-per-process lands.
- `exit()` ends the threads the calling thread started at once; every other
  thread ends itself, and the threads it started, with the same code at its
  next slice of a wait in the library: a futex wait, a sleep, `wait4`, a
  `poll` or `select` with no socket among its descriptors
  (`overlay/src/nonos/sys.c`, `__nonos_end_if_exiting`). A thread that
  never waits there, one that spins or a `poll` on a socket with no time
  limit, goes on running: the kernel has no group exit yet.
- O_EXCL is a STAT before the create, not atomic against another process:
  the OPEN of vfs_pool has no exclusive bit.
- pread and pwrite are a seek, the transfer and a seek back, under a lock
  the library holds for that description: vfs_pool has no positioned READ
  or WRITE. Another process sharing the file is not held by that lock.
- A directory is read a page of children at a time (fd.c, list_dir): LIST
  with `LIST_CHILDREN`, then again after the last child a page gave, until
  one comes back with room to spare. A full page with no new child, from
  a store without pages, is EIO rather than a short read. A directory path
  of 255 bytes is ENAMETOOLONG, as `<dir>/` needs 256. Names over 255 bytes
  are never listed.
- A TCP read sees end of file only through POLL: RECV answers "nothing yet"
  after the FIN of the peer as before it. net.core (the standard image) serves
  POLL and reports the FIN; the legacy split stack does not serve it, and
  there a read at the end of a stream waits until SO_RCVTIMEO or O_NONBLOCK
  ends it. On net.core a reset sets POLL finished bit as a FIN does, so a
  reset connection reads as end of file, not ECONNRESET.
- Only nsh.front listens on the network. A listen by any other program is
  for this machine alone (capsule_net_sockets loopback/listen.rs): net.tcp
  is never asked, and only a connect to 127.0.0.0/8 reaches it, so no
  program takes connections from outside a mixnet while Direct is chosen.
- Loopback, 127.0.0.0/8, is net.sockets' own: a datagram goes to the socket
  bound to its port, and a stream connect pairs at once with the listener
  on its port, or is ECONNREFUSED when none holds it. Nothing reaches
  net.core or a wire, whatever network is chosen. Its queues are bounded,
  and so are the loopback listeners of each process (8) and streams (64).
- Sockets are IPv4 only (net.sockets takes family 4 alone): an AF_INET6
  socket is EAFNOSUPPORT. getaddrinfo still answers AAAA lookups.
- Of the terminal settings, ICANON, ECHO and the input mapping (ISTRIP,
  IGNCR, ICRNL, INLCR) take effect; the rest are kept and given back but
  change nothing. Ctrl+C ends the program while the Terminal edits lines and
  arrives as its byte once keys are raw, whatever ISIG says; a read waits
  for one byte whatever VMIN and VTIME say; the Terminal does its own output
  processing. A change of ICANON or ECHO with stdout not on the Terminal
  (`> f`) is EIO: the Terminal reads the switch from the output of the program.
- Each program keeps its own copy of the terminal settings, starting
  cooked and echoing. That is true when it starts: the Terminal sets both
  modes back when any foreground program ends, a crash included
  (capsule_terminal jobs/reap.rs). Nothing reads the modes back from the
  Terminal, so a child started on the same Terminal (posix_spawn with an
  inherited stdin, above) reports cooked and echoing under a parent that
  turned them off, and restoring its own settings undoes those of the parent.
  That needs the Terminal to answer for its modes.
- posix_spawn needs MkProcSpawn (std/process-spawn, merged to main after
  551bbd3470) and the ProcessSpawn right in the spawning program
  manifest. A child is a signed program in the store, its four files beside
  each other (`.elf`, `.nonos_id_cert.bin`, `.manifest.bin`,
  `.zk_trailer.bin`). The environment, working directory and arguments
  travel in a start blob of at most 32768 bytes and 1024 words, two of
  them kept for the hwcap words of the kernel, the environment in it at
  most 256 variables and 16384 bytes: beyond any of these, posix_spawn
  fails with E2BIG before it asks the kernel (start_blob.c), the answer
  cargo reads as its cue to pass its arguments in a file. The streams of the child take the kernel stdio routes
  (proc-spawn/stdout-routes and stdin-routes, merged with it): a child that
  inherits this process stdout writes where this process does, as it
  writes; one that inherits stdin shares it, as a Unix child shares its
  those of parent; a pipe for stdout makes a child that gets ahead of its reader
  wait instead of losing output (a C child waits in its write, or is answered
  EAGAIN on a non-blocking stdout, and EPIPE once its parent has gone:
  [`console.c`](../overlay/src/nonos/console.c "__nonos_console_write"));
  /dev/null or a closed stdout goes nowhere.
  It has one output stream for stdout and stderr both: a separate pipe for
  stderr reads end of file, and stderr text arrives with stdout
  (proc-spawn/stderr-routes, not merged, would separate them). On a kernel
  without the routes the spawn is made without them, and this process
  copies or drops an inherited or /dev/null stdout only while it waits for
  the child, so such a child that writes a lot meanwhile loses output.
