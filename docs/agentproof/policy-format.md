# AgentProof box policies: the `nonos-box 1` file

A box policy is a short text file that says what a program run in an AgentProof box may write
and which destinations it may connect to. `agentproof policy check` reads it, refuses it with
the line and the reason, or says in plain words what it allows, with the `linux --box` word
it means and the policy hash of that box. The hash is the one the `BOX REPORT` of the run
shows, because the word is checked and hashed by `capsule_linux` code, not a copy of it.

## An example

```
nonos-box 1
# a build agent: it writes its output and a work folder, nothing else
base folders
write /tmp/out
write /home/work
network none
```

```
$ agentproof policy word build.box
allow:/home/work,/tmp/out
```

Run the program in it with `linux --box allow:/home/work,/tmp/out python3 build.py`.

## The lines

- The first line that is not blank or a comment is `nonos-box 1`, the version of the format.
  A reader refuses any other version ([line.rs](../../userland/agentproof_policy/src/format/line.rs#L54 "nonos-box")).
- `base strict`: the `/tmp` of the run itself only. The same box as `linux --box strict`.
- `base offline`: the folders of the run itself: `/tmp`, `/home`, `/root`, `/run`, `/var/tmp` and `/dev/shm` ([`userland/capsule_linux/src/linux/boxed/preset.rs:55`](../../userland/capsule_linux/src/linux/boxed/preset.rs#L55 "OWN")).
  The same box as `linux --box offline`.
- `base folders`: only the folders the `write` lines name; at least one is needed.
- `write <folder>`: a folder from `/`, inside one of the folders of the run itself above, in printable
  ASCII, with no `.`, `..` or empty part and no `/` at its end. At most 16, each named once ([MAX_WRITES](../../userland/agentproof_policy/src/format/words.rs#L25 "MAX_WRITES")).
  Only with `base folders`.
- `network none`: no network. A file has either this line or `connect` lines.
  `network` with anything but `none` is refused: `network is \`none\`; name each destination
  on a connect line` ([line.rs](../../userland/agentproof_policy/src/format/line.rs#L70 "network")).
- `connect <address or name>:<port>`: a destination the program may open a TCP connection
  to: an IPv4 address whole, or a name, and one port from 1 to 65535. At most 64 ([MAX_CONNECTS](../../userland/agentproof_policy/src/format/words.rs#L27 "MAX_CONNECTS")), each named
  once (`API.example.com:443` and `api.example.com:443` are one), with no comma. Only with
  `base folders`, and never with `network none`. Each becomes a `net:` item of the box word.
- A line whose first word starts with `#` is a comment. Blank lines are skipped.

Words are separated by spaces. Lines may come in any order after the header. `base` and
`network` are each named once; a file names `network none` or at least one `connect` line. A
file is printable ASCII, spaces and newlines, at most 16384 bytes ([MAX_FILE](../../userland/agentproof_policy/src/format/mod.rs#L30 "MAX_FILE")); a tab or carriage return
is refused ([line.rs](../../userland/agentproof_policy/src/format/line.rs#L41 "printable")). Any other line is refused, never skipped. The box word a file makes is at most
255 bytes ([MAX_WORD](../../userland/agentproof_policy/src/compile.rs#L32 "MAX_WORD")).

## A box with destinations

```
nonos-box 1
base folders
write /tmp/out
connect api.example.com:443
connect 10.0.2.2:80
```

```
$ agentproof policy word api.box
allow:/tmp/out,net:api.example.com:443,net:10.0.2.2:80
```

Every box runs in the terminal role of the personality, which holds no network. A box naming
destinations is granted the anonymity network by net.anon and net.socks5, which read the
box from the command line of the run as the kernel set it and open a stream only to a
destination it names. In it:

- A program may open TCP connections to the destinations listed and to no other. A
  connection to anything else, and any UDP datagram, is refused and counted as `network`.
- Each connection goes over the anonymity network the system uses (the Nym mixnet, or
  Tor when it is chosen), never directly, whatever the default network is.
- A name is answered by NONOS itself; the lookup never leaves the machine.
- A program with no policy of its own gets the network the box names. A program with a
  published policy gets it only if its own policy grants the network, and is then held to
  its own destinations and those of the box both; a box never widens a published policy. A program
  with a published policy and no network starts in a box naming destinations, and each
  connection it tries is refused as needing `NET_ANON`.
- Each program the run starts is held to the same list.

The report lists the destinations the box allowed and each one the run connected to, and
a `[BOX-NET]` line before the `[BOX]` line logs both (see
[Run a program in a box](../using/linux-box.md)).

## Learning a file

`linux --box learn <program>` ends its report with the tightest file that would let a run do
what that one did ([Learn a box](../using/linux-box.md)). Copy it into a file and check it
here before you run anything in it.

## What every box allows

Every box gives a terminal and execve, and each program the run starts is held to the same
box. The image is read-only. A box without `connect` lines has no network. A program gets
what both the box and its own policy allow, so a folder in `/home` or `/root` is writable
only when the policy of the program itself gives it a home. The folders of the run are new at its start
and wiped at its end. See [Run a program in a box](../using/linux-box.md).

## The command

```
agentproof policy check <file>   what it allows, in plain words, with its word and hash
agentproof policy word <file>    the box word only
agentproof policy hash <file>    the policy hash only
```

It exits 0 for a policy, 1 when the file is refused (`agentproof: refused: <file>:<line>:
<reason>`, or no line when something is missing), and 2 when the command is wrong or the file
cannot be read. It builds on the host: `cargo build --release` in `userland/agentproof_policy`.

## What this does not claim

The counts in the report of a box are the enforcement of capsule_linux, not the sealed record of the kernel.
A policy file is not signed and is not carried in any receipt in this release.

## Where this comes from

- The format: `userland/agentproof_policy/src/format/` ([format/mod.rs](../../userland/agentproof_policy/src/format/mod.rs#L17 "nonos-box 1")).
- The box, its rules and its hash, mounted from `userland/capsule_linux/src/linux/boxed/`.
- The proofs: `userland/agentproof_proofs`, its mutants (`mutants.py`) and fuzz target
  `policy_file` ([policy_file.rs](../../userland/agentproof_proofs/fuzz/fuzz_targets/policy_file.rs#L25 "fuzz_target")).
