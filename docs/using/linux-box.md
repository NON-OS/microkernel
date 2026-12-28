# Run a program in a box

Run a Linux program, one you did not write or one a model wrote, in a sealed box, and read a report of everything it tried that the box refused.

## Parts

- [The report, and boxes for automation](linux-box-report.md)

## Run it

Type `linux --box`, the box, then the program and its arguments, in the Terminal:

```
linux --box strict sh -c 'echo ok > /tmp/out; echo no > /home/out; nc 10.0.0.1 80'
linux --box offline python3 script.py
linux --box allow:/tmp/out,/home/work python3 build.py
linux --box allow:/tmp/out,net:api.example.com:443 python3 agent.py
```

The Terminal takes at most 64 words on a line, so after `linux --box <box>` a program has 61 words for itself and its arguments ([`userland/nonos_shell/src/parse/types.rs:19`](../../userland/nonos_shell/src/parse/types.rs#L19 "MAX_ARGS")).

## The boxes

| Box | Network | What it may write |
|---|---|---|
| `strict` | none | only `/tmp`, the scratch folder of the run itself |
| `offline` | none | the folders of the run itself: `/tmp`, `/home`, `/root`, `/run`, `/var/tmp`, `/dev/shm` |
| `allow:<folder>,...` | none | only the folders named |
| `allow:<folder>,...,net:<host>:<port>,...` | TCP to the destinations named, and no other | only the folders named |
| `learn` | none; each destination tried is recorded | the folders of the run itself, each path recorded; not enforced as a policy (see [Learn a box](#learn-a-box)) |

A `strict` box also holds the whole run, every process it forks and every program it execs, to 512 MiB: its pages and what its scratch folder may keep, whose 16 MiB is set aside whole ([`userland/capsule_linux/src/linux/boxed/memory.rs:27`](../../userland/capsule_linux/src/linux/boxed/memory.rs#L27 "STRICT")). A mapping, a break moved, a reservation committed or a fork past it is refused with ENOMEM, and counted in the report as `memory`; pages given back by `munmap`, an exec or an exit are room again. A page counts once it is mapped, touched or not. An `allow:` box names a ceiling of its own with a `mem:<MiB>` item, from 1 to 2047, below the memory a guest is told the machine has; a box word that names one hashes with it, and one that names none hashes as before. The other boxes hold no memory ceiling of their own. The first refusal of a run is said in the log on a `[LINUX] box memory:` line.

An `allow:` box names its folders with commas between and no spaces. A folder is a path from `/` inside one of the folders of the run itself, such as `/tmp/out` or `/home/work`, in printable ASCII. A folder anywhere else, a folder ending in `/`, or one with `.` or `..` in it is refused.

## A box with destinations

An `allow:` item `net:<address or name>:<port>` names a destination: an IPv4 address whole or a name, and one port. A box names at most 64. A box without one has no network.

The Terminal runs every box in the terminal role of the personality, which holds no network. A box naming destinations is granted the anonymity network by net.anon and net.socks5 themselves, which read the box from the command line of the run as the kernel set it and open a stream only to a destination it names. In it:

- The program may open TCP connections to the destinations named and to no other. A connection anywhere else, and any UDP datagram, is refused and counted as `network`.
- Each connection goes over the anonymity network the system uses (the Nym mixnet, or Tor when it is chosen), never directly, even when the default network is Direct.
- A name is answered by NONOS itself; the lookup never leaves the machine.
- A program with no policy of its own gets the network the box names. A program with a published policy gets it only if its own policy grants the network, and is then held to its own destinations and to those of the box, both. A box never widens a published policy; such a program with no network starts, and each connection it tries is refused as needing `NET_ANON`.
- Each program the run starts is held to the same list.

Every box lets the program use the terminal and start other programs. Each program it starts is held to the same box. The image itself, the Linux tree the programs come from, is always read-only.

A box only takes rights away from a published policy: a program gets what both the box and its own policy allow. The one thing a box gives is the network it names, to a program with no policy of its own. The folders of the run itself are new at its start and wiped at its end.

A box named wrongly is refused before anything runs, with the reason, such as `linux: --box refused: a folder is inside /tmp, /home, /root, /run, /var/tmp or /dev/shm`. `linux --box` with no box or no program prints the usage line.

## Learn a box

`linux --box learn <program>` runs the program once to learn the box it needs, not to hold it to one. A learn run is never an enforced run, and says so:

- It is held as `offline` with no network: it may write only the folders of the run itself, which are new at its start and wiped at its end, and every connection is refused. Nothing is let through that `offline` would refuse.
- It records each path it wrote and each destination it tried to connect to. So that a connection names where it was going, it may open an internet socket, but every connection is still refused and counted as `network`. A name it looks up is answered by NONOS itself, as in any box.
- Its report has `mode     LEARN, not enforced: ...` under its policy line, its `[BOX]` line has `preset=learn enforced=no`, and its policy hash is its own, never `offline`.
- Only the word `learn` makes a learn run. `strict`, `offline` and every `allow:` box are enforced, and a learn run never runs in the network role.

Its report ends with the tightest `nonos-box 1` file that would let a run do what this one did:

```
  learned  the tightest nonos-box 1 file for what it did:
    nonos-box 1
    # learned from one run; check it before you use it
    base folders
    write /tmp/out
    connect api.example.com:443
```

- A `write` line for the folder of each path, or the path itself when its folder is one of those of the run itself: `mkdir /tmp/out` then writing `/tmp/out/b` learns `write /tmp/out`, not all of `/tmp`. Past 16 folders, or more than the box word holds, they widen to the folder just under one of the run itself, then to the folders of the run itself.
- A `connect` line for each destination it tried, or `network none`.
- `base strict` and `network none` for a run that wrote nothing and connected nowhere.
- Comments for what no file can name or allow: a path with a byte no folder may have, and what it was refused that no line allows (such as `exec 1`). If the destinations are too many for one box word, the file says so.

Read the file before you use it: it is what one run did, not what the program may need on another. Save it, check it with `agentproof policy check FILE` on a build machine (it is not a command on NONOS), and run with the word it gives.

## Where this comes from

- The boxes, the hash and the report: `userland/capsule_linux/src/linux/boxed/`.
- The report taken and drawn by the Terminal: `userland/capsule_terminal/src/jobs/box_hold.rs`, `box_screen.rs`, `box_draw.rs`, `box_wait.rs`, `box_log.rs` and `box_missing.rs`.
- How a box narrows the policy of a program: `userland/capsule_linux/src/linux/app/identity_box.rs`.
- The tests: `userland/capsule_linux_proofs/src/tests/boxed/`, `userland/terminal_line_proofs/src/jobs/box_*`, and the fuzz target `box_word` in `userland/capsule_linux_proofs/fuzz/`.

## See also

- [Linux programs](linux-programs.md)
- [Terminal](terminal.md)
