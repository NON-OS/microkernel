# Linux programs: files and network

What files a Linux program sees, how to share files with it, and how it reaches the network.

## Files: what a program sees, and how to share them

- The Linux tree is read-only to a program, and a write to it is answered with `read-only file system` ([`store_err.rs:32`](../../userland/capsule_linux/src/linux/file/held/store_err.rs#L32 "EROFS")).
- Each run gets its own `/tmp`, `/dev/shm`, `/home`, `/root`, `/run` and `/var/tmp`. They are made when the program starts and removed when it ends ([`rule.rs:23`](../../userland/capsule_linux/src/linux/file/private/rule.rs#L23 "PRIVATE")).
- Those directories hold at most 16 MiB and 1536 names together. Past either, a write fails with ENOSPC ([`sizes.rs:74-75`](../../userland/capsule_linux/src/linux/file/system/declared/sizes.rs#L74-L75 "PRIVATE")).
- A program whose box grants a home keeps `/home` and `/root` as its home for the boot instead, held to its own size: 16 MiB, more for a few listed apps, and for a toolchain image a size made for a build from what the file store holds ([files and persistence](files-persistence.md#the-home-of-a-linux-app)).

So a file a program writes is gone when it exits. Move data between NONOS and a program with the redirects of the Terminal:

- `< file` reads a NONOS file and gives it to the program as its whole input, then the end of input. The file must be smaller than 1 MiB ([`stdin_queue.rs:32`](../../userland/capsule_terminal/src/jobs/stdin_queue.rs#L32 "QUEUE_MAX")).
- `> file` and `>> file` keep what the program writes to standard output and put it in the NONOS file when the program ends. Standard error stays on the screen. Output past 1 MiB is not kept, and the Terminal says so ([`capture_end.rs:46`](../../userland/capsule_terminal/src/jobs/capture_end.rs#L46 "MiB")). `>` empties the file before the program starts, and a program stopped with `Ctrl+C` has none of its output written ([`capture_end.rs:52`](../../userland/capsule_terminal/src/jobs/capture_end.rs#L52 "stopped")).
- A pipe into or out of a Linux program is refused. Run the pipe inside the program instead: the Terminal says `use: linux sh -c 'prog | grep x'` ([`tool_admit.rs:35`](../../userland/nonos_shell/src/tool_admit.rs#L35 "linux")).

```
linux python3 < script.py > out.txt
linux sh -c 'ls /usr/bin | wc -l'
```

Not tested in this release.

See [Files](files.md) for the NONOS side.

## Network

A program started with `linux` has no internet unless a box names where it may go: only `linux --box allow:net:<host>:<port>` lets it open streams, and only to those destinations, over the anonymity network ([Linux box](linux-box.md)). The kernel starts the personality for the Terminal in the role `app.linux.term.1` or `app.linux.term.2`, which asks for no optional [capability](../overview/glossary-boot-root-record.md#capability), so the network services refuse it ([`roles.rs:27-31`](../../src/userspace/capsule_linux/terminal/roles.rs#L27-L31 "name")). `wget`, or an HTTP request from `python3`, to an internet host fails.

Inside the family of the program itself, sockets work: it may bind and listen on 127.0.0.0/8 and use Unix sockets ([`bind.rs:17`](../../userland/capsule_linux/src/linux/net/bind.rs#L17 "bind")). A bind or listen anywhere else is EACCES, a datagram leaving the family is ENETUNREACH, and a raw socket is EPERM ([`policy.rs:17-20`](../../userland/capsule_linux/src/linux/net/policy.rs#L17-L20 "capsule")).

Once a program has opened a Qwen model, its family gets no internet socket in any role ([`offline.rs:17-18`](../../userland/capsule_linux/src/linux/net/offline.rs#L17-L18 "family")).
