# AgentProof quickstart: the box as a file, and automation

Steps 4 and 5 of the [quickstart](quickstart.md): keep the box as a policy
file, and run it from automation. The agent is the one of
[step 1](quickstart-run.md#1-write-the-agent).

## 4. Keep the box as a file

Write the box as a `nonos-box 1` policy file and check it before you run anything:

```
nonos-box 1
base folders
write /tmp/out
network none
```

```
$ agentproof policy word out.box
allow:/tmp/out
$ agentproof policy hash out.box
2713c4db3da1c423003faebaa7beac7dba55687e9552455f935ee0f7bc8ad1cf
```

That hash is the one the report of the booted run gave for `allow:/tmp/out`: the file and the box
are the same policy. `agentproof policy check` explains a file in plain words.
`agentproof` runs on your own machine: `cargo build --release` in `userland/agentproof_policy` ([agentproof.rs](../../userland/agentproof_policy/src/bin/agentproof.rs#L25 "main")).
[The format](policy-format.md).

## 5. For automation

A build with `capsule-serial-debug` writes one line per run to the serial log ([line.rs](../../userland/capsule_linux/src/linux/boxed/line.rs#L31 "preset"), [line.rs](../../userland/capsule_linux/src/linux/boxed/line.rs#L39 "source=capsule_linux")):

```
[BOX] v=1 preset=allow policy=2713c4db… refused=6 write=4 network=2 exec=0 jit=0 display=0
models=0 call=0 barred=0 unserved=0 started=yes exit=0 source=capsule_linux
```

(one line on the log, wrapped here). A run whose report did not arrive whole writes
`[BOX-MISSING] v=1 report=… capsule_failed=… exit=… source=terminal` instead ([box_missing.rs](../../userland/capsule_terminal/src/jobs/box_missing.rs#L18 "BOX-MISSING")). Treat that,
or no `[BOX]` line at all, as a failed run.
