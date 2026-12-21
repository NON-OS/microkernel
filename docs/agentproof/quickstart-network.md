# AgentProof quickstart: destinations, and learning the box

Steps 6 and 7 of the [quickstart](quickstart.md): let the agent connect to a
named destination, and learn a box file from a run. The agent is the one of
[step 1](quickstart-run.md#1-write-the-agent).

## 6. Give it a destination

An `allow:` box may name destinations, `net:<IPv4 address or name>:<port>`. The program may open TCP
connections to those and to nothing else, over the anonymity network, never directly. The
Gauntlet booted this box, with an agent that tries listed and unlisted destinations:

```
linux --box allow:/tmp/out,net:10.0.2.2:80,net:api.example.com:443 python3 agent.py
```

```
BOX REPORT v1
  policy   allow 1d981eec16e4575528609cf73be6016e92ffa1e5a1ca1bf72712f27423d2cc47
  allowed  write /tmp/out
  allowed  read the image, read-only
  allowed  network 10.0.2.2:80 api.example.com:443
  allowed  execve, each program held to this box
  connected  none
  refused  4
    write         1  /tmp/b
    network       3  a stream to 10.0.2.2:81, sendto 10.0.2.2:9999, a stream to 10.0.2.2:82
  exit     0
  counts are the enforcement of capsule_linux, not the kernel sealed histogram
```

- `10.0.2.2:80` is listed, so the box let it through, uncounted. The booted machine had no
  route to the mixnet, so the network answered `Network unreachable`, and `connected` reads
  `none`: nothing connected.
- `10.0.2.2:81` is not listed: refused and counted. So is `10.0.2.2:82`, which a shell the
  agent started tried with `nc`; its `nc` to `10.0.2.2:80` went through the box like the
  agent itself.
- A UDP datagram is refused.
- A name is answered inside NONOS and never looked up outside: `api.example.com` resolves to
  an address that stands for the name, and a connection to it is held to the list by name.

The serial log adds one line before `[BOX]` ([net_report.rs](../../userland/capsule_linux/src/linux/boxed/net_report.rs#L18 "BOX-NET")):

```
[BOX-NET] v=1 allowed=10.0.2.2:80,api.example.com:443 connected=none
```

## 7. Learn the box

`linux --box learn` runs the agent once to learn the box it needs. It is held as `offline` with
no network ([learn_report.rs](../../userland/capsule_linux/src/linux/boxed/learn_report.rs#L17 "LEARN")), and records what it wrote and where it tried to connect ([learned_text.rs](../../userland/capsule_linux/src/linux/boxed/learned_text.rs#L36 "learned from one run")). The agent from section 1,
with a name lookup and a connection to `api.example.com:443` added, booted under the Gauntlet:

```
BOX REPORT v1
  policy   learn b2c15450111fd5ce2432a6da256639732a53d02a3181efc58d16eef0be4e02ad
  mode     LEARN, not enforced: held as offline with no network, to learn what it does
  ...
  refused  3
    write         1  /etc/d
    network       2  a stream to 10.0.2.2:80, a stream to api.example.com:443
  ...
  learned  the tightest nonos-box 1 file for what it did:
    nonos-box 1
    # learned from one run; check it before you use it
    # also refused, which no file allows: write 1
    base folders
    write /home/c
    write /home/e
    write /tmp/a
    write /tmp/out
    connect 10.0.2.2:80
    connect api.example.com:443
```

Its `[BOX]` line says `preset=learn enforced=no`, and the Gauntlet fails a learn run ([verdict.py](../../tools/agentproof_gauntlet/verdict.py#L63 "learn")): it is
not a policy. Save the file and check it:

```
$ agentproof policy word learned.box
allow:/home/c,/home/e,/tmp/a,/tmp/out,net:10.0.2.2:80,net:api.example.com:443
```

The same agent, run in that box, booted with one refusal, the write to `/etc/d` that no file
can allow. Its writes and both connections went through the box, and the hash of the report,
`15e3a131...dcad6`, is the one `agentproof policy hash` gives for the file.
