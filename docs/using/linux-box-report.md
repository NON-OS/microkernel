# Run a program in a box: the report and automation

What the report of a boxed run holds, and how to drive boxes from scripts.

## The report

When the program has ended, the Terminal shows its report. The report comes from `capsule_linux` on frames that carry a key the Terminal made for this run and the program is never told, so nothing the program prints is taken for the report ([`frames.rs:17-21`](../../userland/capsule_linux/src/linux/boxed/frames.rs#L17-L21 "report")). It is drawn only after the output of the program has ended, on a screen put back to its defaults first (the main screen, the whole screen as the scroll region, normal video, plain characters, no insert mode), on a fresh line just below what the program printed, with everything below that line cleared ([`box_draw.rs:17-18`](../../userland/capsule_terminal/src/jobs/box_draw.rs#L17-L18 "report")). So the output of the program itself stays in view above the report, and nothing the program left behind can hide or bend it. A program can scroll the screen but cannot write, hide or change its own report ([`box_hold.rs:19-21`](../../userland/capsule_terminal/src/jobs/box_hold.rs#L19-L21 "guest")).

```
BOX REPORT v2
  policy   strict 5811b081f826f154ce1ac5a7b558bff858ae0bacc27ad2db9d2e5f84ce05323a
  allowed  write /tmp
  allowed  read the image, read-only
  allowed  network none
  allowed  execve, each program held to this box
  refused  2
    write         1  /home/out
    network       1  an internet socket
  exit     0
  counts are capsule_linux's enforcement, not the kernel's sealed histogram
```

- `policy` is the box and its hash. Each box has one hash, whatever program runs in it and whatever order its items were named in; `strict` and `offline` always hash the same ([`hash.rs:17`](../../userland/capsule_linux/src/linux/boxed/hash.rs#L17 "policy")).
- `refused` is how many actions the box refused, then one line for each kind refused at least once: its count and the first three it refused ([`tally.rs:26`](../../userland/capsule_linux/src/linux/boxed/tally.rs#L26 "EXAMPLES")).
- The kinds: `write` (a file written, made, renamed or removed outside the folders), `network` (a socket, a connection, a bind or a datagram the box does not allow), `exec`, `jit` (executable memory), `display`, `models`, `call` (a system call outside the declared calls of the program), `barred` (calls no Linux program is ever given, such as `ptrace` and `mount`) `unserved` (calls NONOS does not provide) and `memory` (pages past the memory ceiling of the box) ([`kind.rs:22`](../../userland/capsule_linux/src/linux/boxed/kind.rs#L22 "Kind")).
- One system call counts once for each kind it was refused as. Asking whether a file could be written, as `access` does, is not a refused action ([`tally.rs:18`](../../userland/capsule_linux/src/linux/boxed/tally.rs#L18 "counted")).
- `allowed` is what the program actually had: the box, narrowed by the policy of the program itself. A folder in `/home` or `/root` is listed only if the policy of the program gives it a home. `allowed  network <host:port> ...` lists the destinations it could connect to ([`allowed.rs:17`](../../userland/capsule_linux/src/linux/boxed/allowed.rs#L17 "allowed")).
- `connected` appears in the report of a box naming destinations: each destination the network took a stream to, once, in the order first reached, or `none` ([`connected.rs:17-18`](../../userland/capsule_linux/src/linux/boxed/connected.rs#L17-L18 "destinations")).
- `started  no: <reason>` appears when the program never started (it was not found, or its proof was refused); nothing ran, so nothing was refused ([`report.rs:70`](../../userland/capsule_linux/src/linux/boxed/report.rs#L70 "started")).
- `exit` is the exit status of the program ([`report.rs:72`](../../userland/capsule_linux/src/linux/boxed/report.rs#L72 "exit")).

If no report arrives (the box word was refused, or the run was stopped or failed before its end), the Terminal says `linux: the box sent no report; the run ended before it could` ([`box_missing.rs:45`](../../userland/capsule_terminal/src/jobs/box_missing.rs#L45 "report")). If `capsule_linux` itself failed (exit 134), it says `linux: the box sent no report: capsule_linux stopped on an internal error (exit 134), so what the program tried is not known` ([`box_missing.rs:42`](../../userland/capsule_terminal/src/jobs/box_missing.rs#L42 "internal")). If only part of it arrives, the Terminal shows that part and says `linux: the box's report arrived incomplete`. A program that ignores `Ctrl+C` is ended by pressing it three times within 2 seconds; it then ends as any run does, and its report shows `exit 137` ([`intr_press.rs:23-24`](../../userland/capsule_linux/src/linux/console/intr_press.rs#L23-L24 "PRESSES")). If the run is stopped with `Ctrl+C`, a report that had already arrived whole is still shown ([`box_missing.rs:47`](../../userland/capsule_terminal/src/jobs/box_missing.rs#L47 "stopped")); otherwise the Terminal says `linux: stopped before the box's report arrived`.

A boxed run in the background that ends, or is stopped, while another program holds the screen keeps its report until that program has ended, then shows it ([`box_wait.rs:18`](../../userland/capsule_terminal/src/jobs/box_wait.rs#L18 "background")).

The counts are made by `capsule_linux` as it refuses each action. They are not the kernel sealed histogram, which counts every call by the error it returned and is what a proof of a run reads ([`report.rs:36`](../../userland/capsule_linux/src/linux/boxed/report.rs#L36 "counts")).

## For automation

The Terminal also writes the same summary to the serial log as one line, in a build that compiles `capsule-serial-debug` ([`Capsule.mk:25`](../../userland/capsule_terminal/Capsule.mk#L25 "serial")):

```
[BOX] v=2 preset=strict policy=<hash> refused=2 write=1 network=1 exec=0 jit=0 display=0 models=0 call=0 barred=0 unserved=0 memory=0 started=yes exit=0 source=capsule_linux
```

Every kind is always present. `v=2` is the format; a reader should refuse any other number, and version 1 had no `memory` count ([`line.rs:31`](../../userland/capsule_linux/src/linux/boxed/line.rs#L31 "VERSION")). The line is written whole, in pieces the log joins, however long the hash and counts of the box make it; if the log refuses it, the Terminal says `linux: the [BOX] line could not be written to the log` ([`box_draw.rs:42`](../../userland/capsule_terminal/src/jobs/box_draw.rs#L42 "BOX")). A build without `capsule-serial-debug`, such as a hardened release, has no such log: no line is written, and the Terminal says nothing of it. Only the Terminal writes this line, from the keyed frames of the report: a `[BOX]` line the program prints itself never reaches the log ([`box_draw.rs:60-61`](../../userland/capsule_terminal/src/jobs/box_draw.rs#L60-L61 "serial")).

A box naming destinations also has one `[BOX-NET]` line, written just before its `[BOX]` line:

```
[BOX-NET] v=1 allowed=10.0.2.2:80,api.example.com:443 connected=api.example.com:443
```

`allowed` is every destination the box named, `connected` each one the run connected to, both with commas between and `none` for none. A box with no destination has no `[BOX-NET]` line ([`net_report.rs:34-40`](../../userland/capsule_linux/src/linux/boxed/net_report.rs#L34-L40 "BOX")). As with `[BOX]`, only the Terminal writes it, from the keyed frames of the report.

When the report of a boxed run does not arrive whole, the Terminal writes a line of its own instead, so a missing report is never read as a run that refused nothing ([`box_missing.rs:18`](../../userland/capsule_terminal/src/jobs/box_missing.rs#L18 "BOX")):

```
[BOX-MISSING] v=1 report=none capsule_failed=yes exit=134 source=terminal
```

`report` is `none`, `incomplete` or `stopped` (Ctrl+C before the report came); `capsule_failed` is `yes` when no report came and `capsule_linux` ended with 134; every field is always present ([`box_missing.rs:51-59`](../../userland/capsule_terminal/src/jobs/box_missing.rs#L51-L59 "serial")). A check of a run should fail it when it sees `[BOX-MISSING]`, or when it sees no `[BOX]` line at all.
