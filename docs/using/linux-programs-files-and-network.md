# Linux programs: files and network

What files a Linux program sees, how to share files with it, and how it reaches the network.

## Files: what a program sees, and how to share them

- The Linux tree is read-only to a program, and a write to it is answered with `read-only file system`.
- Each run gets its own `/tmp`, `/dev/shm`, `/home`, `/root`, `/run` and `/var/tmp`. They are made when the program starts and removed when it ends.
- Those directories hold at most 16 MiB and 1536 names together. Past either, a write fails with ENOSPC.

So a file a program writes is gone when it exits. Move data between NONOS and a program with the redirects of the Terminal:

- `< file` reads a NONOS file and gives it to the program as its whole input, then the end of input. The file must be smaller than 1 MiB.
- `> file` and `>> file` keep what the program writes to standard output and put it in the NONOS file when the program ends. Standard error stays on the screen. Output past 1 MiB is not kept, and the Terminal says so. `>` empties the file before the program starts, and a program stopped with `Ctrl+C` has none of its output written.
- A pipe into or out of a Linux program is refused. Run the pipe inside the program instead: the Terminal says `use: linux sh -c 'prog | grep x'`.

```
linux python3 < script.py > out.txt
linux sh -c 'ls /usr/bin | wc -l'
```

Not tested in this release.

See [Files](files.md) for the NONOS side.

## Network

A program started with `linux` has no internet. The kernel starts the personality for the Terminal in the role `app.linux.term`, which asks for no optional [capability](../overview/glossary-boot-root-record.md#capability), so the network services refuse it. `wget`, or an HTTP request from `python3`, to an internet host fails.

Inside the family of the program itself, sockets work: it may bind and listen on 127.0.0.0/8 and use Unix sockets. A bind or listen anywhere else is EACCES, a datagram leaving the family is ENETUNREACH, and a raw socket is EPERM.

Once a program has opened a Qwen model, its family gets no internet socket in any role.
