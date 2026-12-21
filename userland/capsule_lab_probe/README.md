# capsule_lab_probe

`lab.probe` is a probe that checks `net.raw` on a lab build. At boot it opens one raw socket
through `net.raw`, sends a TCP SYN to ports 9000, 9001, 9002, 9003 and 22 on the host of the lab,
reads back what the lab card hears for 3 s, prints the result on the serial line and exits. It
serves nothing on its port
([`userland/capsule_lab_probe/src/main.rs:17-24`](src/main.rs#L17-L24 "lab.probe"),
[`userland/capsule_lab_probe/src/send.rs:27`](src/send.rs#L27 "PORTS"),
[`userland/capsule_lab_probe/src/listen.rs:29`](src/listen.rs#L29 "LISTEN_MS")).

## The lab it reads

The lab (the address of the lab card and its networks) comes as the two spawn arguments of the
probe, the same ones `net.raw` gets
([`src/userspace/capsule_lab_probe/lab_args.rs:19-27`](../../src/userspace/capsule_lab_probe/lab_args.rs#L19-L27 "LAB_NETS")).
The probe reads them, at most 256 bytes, with the parser of `net.raw`, mounted by `#[path]`
([`userland/capsule_lab_probe/src/main.rs:32-33`](src/main.rs#L32-L33 "capsule_net_raw/src/lab/mod.rs"),
[`userland/capsule_lab_probe/src/run.rs:35-39`](src/run.rs#L35-L39 "args_into")).
The host of the lab is the address of the first lab network plus 2, where the QEMU user network
puts its host
([`userland/capsule_lab_probe/src/run.rs:41-44`](src/run.rs#L41-L44 "wrapping_add(2)")).
The `lab` profile gives the card at `00:10.0`, address `10.9.0.15`, network `10.9.0.0/24`
([`tools/nix/config.nix:186-189`](../../tools/nix/config.nix#L186-L189 "10.9.0.0/24")).

## What it does

1. Sets up the heap (exit 1 on failure) and runs; the exit status is what the run returns
   ([`userland/capsule_lab_probe/src/main.rs:45-50`](src/main.rs#L45-L50 "run::run()")).
2. Looks `net.raw` up by name up to 300 times, 100 ms apart, so about 30 s
   ([`userland/capsule_lab_probe/src/raw.rs:34-44`](src/raw.rs#L34-L44 "0..300")).
3. Sends `OP_OPEN` asking for inject and capture; any status other than `E_OK` ends the run
   ([`userland/capsule_lab_probe/src/run.rs:57-61`](src/run.rs#L57-L61 "OP_OPEN")).
4. Builds each SYN from the lab card address, source port 40000, window 1024, TTL 64, sequence
   `0x1000_0000 + i`, and sends it with `OP_SEND`, retrying `E_AGAIN` up to 30 times, 100 ms apart,
   while `net.raw` resolves the host
   ([`userland/capsule_lab_probe/src/send.rs:29-48`](src/send.rs#L29-L48 "E_AGAIN"),
   [`userland/capsule_lab_probe/src/scan/mod.rs:24-49`](src/scan/mod.rs#L24-L49 "SOURCE_PORT")).
5. Calls `OP_RECV` for 3000 ms, pausing 20 ms on `E_AGAIN` and stopping on any other refusal
   ([`userland/capsule_lab_probe/src/listen.rs:40-60`](src/listen.rs#L40-L60 "OP_RECV")).
6. Reads each frame: an IPv4 frame with either end outside every lab network is foreign; a TCP
   frame from the host to the card at port 40000 is open on SYN-ACK and closed on RST; anything
   else (ARP, another conversation, a frame that does not parse) is other
   ([`userland/capsule_lab_probe/src/scan/seen.rs:39-63`](src/scan/seen.rs#L39-L63 "Seen::Foreign")).
7. Sends `OP_CLOSE`, prints the report and returns 0
   ([`userland/capsule_lab_probe/src/run.rs:65-67`](src/run.rs#L65-L67 "OP_CLOSE")).

## What it prints and how a run is judged

Each line starts with `[LAB-PROBE]` and goes out through `debug_line`
([`userland/capsule_lab_probe/src/io.rs:29-32`](src/io.rs#L29-L32 "[LAB-PROBE]")):

| Line | Meaning | Source |
|---|---|---|
| `<host> open [..] closed [..]` | ports that answered SYN-ACK and ports that answered RST, sorted | [`userland/capsule_lab_probe/src/io.rs:48`](src/io.rs#L48 "open {open:?}") |
| `captured N frames, M with an end outside the lab` | every frame read, and the foreign ones | [`userland/capsule_lab_probe/src/io.rs:49`](src/io.rs#L49 "captured") |
| `done: the lab segment only` | M is 0: the pass line | [`userland/capsule_lab_probe/src/io.rs:50-54`](src/io.rs#L50-L54 "done: the lab segment only") |
| `done: FRAMES FROM OUTSIDE THE LAB` | M is above 0 | [`userland/capsule_lab_probe/src/io.rs:53`](src/io.rs#L53 "FRAMES FROM OUTSIDE THE LAB") |
| `SYN to <port> not sent, status S` | still refused after 30 tries; the run goes on | [`userland/capsule_lab_probe/src/send.rs:45-47`](src/send.rs#L45-L47 "not sent") |
| `receive refused, status S` | listening stops early | [`userland/capsule_lab_probe/src/listen.rs:49-51`](src/listen.rs#L49-L51 "receive refused") |

It exits 1 after one line when its arguments are not a lab (`no lab in my arguments`), when
`net.raw` never registers (`net.raw never came up`), or when `OP_OPEN` is refused
(`open refused, status S`)
([`userland/capsule_lab_probe/src/run.rs:47-61`](src/run.rs#L47-L61 "never came up")).
It checks only what the lab card heard while it listened; it does not show that nothing else
left the machine. Not tested in this release.

## Calls and capabilities

Its calls are `MkArgs`, `MkServiceLookup`, `MkIpcCall` to `net.raw`, `MkIpcRecvFrom` on its own
port 4454 only as a timed wait, `MkTimeMillis`, `MkDebug` and `MkExit`
([`userland/capsule_lab_probe/src/io.rs:26-42`](src/io.rs#L26-L42 "OWN_PORT")).
`userland/net_raw_proofs` scans the source for every such call and holds it against the bits the
manifest grants; `MkArgs` needs only a valid token, not CoreExec
([`userland/net_raw_proofs/src/manifest/mod.rs:33-38`](../net_raw_proofs/src/manifest/mod.rs#L33-L38 "mk_args"),
[`userland/net_raw_proofs/src/manifest/mod.rs:62`](../net_raw_proofs/src/manifest/mod.rs#L62 "capsule_lab_probe")).

`CAPSULE_REQUIRED_CAPS := 0xC00000000019`: CoreExec, IPC, Memory, RawNetInject and
RawNetCapture, both raw bits for its one socket; `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, for
its serial lines
([`userland/capsule_lab_probe/Capsule.mk:14-18`](Capsule.mk#L14-L18 "CAPSULE_REQUIRED_CAPS")).
Only a lab kernel lets it keep the raw bits
([`Cargo.toml:464-468`](../../Cargo.toml#L464-L468 "nonos-lab-raw-net")). The kernel mirror
requests CoreExec, IPC, Memory, `serial_debug_cap()`, RawNetInject and RawNetCapture
([`src/userspace/capsule_lab_probe/spawn.rs:56-61`](../../src/userspace/capsule_lab_probe/spawn.rs#L56-L61 "serial_debug_cap")).
Service `service:4454:lab.probe`, reply `reply:4455:endpoint.lab.probe.reply`
([`userland/capsule_lab_probe/Capsule.mk:12-13`](Capsule.mk#L12-L13 "CAPSULE_SERVICE_ENDPOINT")).

## Where it runs

| Item | Value | Source |
|---|---|---|
| Development only | `CAPSULE_DEV_ONLY := 1` | [`userland/capsule_lab_probe/Capsule.mk:20`](Capsule.mk#L20 "CAPSULE_DEV_ONLY") |
| Feature chain | `nonos-capsule-lab-probe` needs `nonos-capsule-net-raw`, which needs `nonos-lab-raw-net` | [`Cargo.toml:376-379`](../../Cargo.toml#L376-L379 "nonos-capsule-lab-probe") |
| Profile | `lab`, the only one that turns them on | [`tools/nix/config.nix:176-182`](../../tools/nix/config.nix#L176-L182 "nonos-capsule-lab-probe") |
| Spawn | init starts it after `net.raw`, boot-log prefix `LAB-PROBE` | [`src/userspace/init/spawn_plan/network/spawn_raw.rs:29-36`](../../src/userspace/init/spawn_plan/network/spawn_raw.rs#L29-L36 "LAB-PROBE") |

## Host proofs

`userland/net_raw_proofs` mounts `src/scan/mod.rs`
([`userland/net_raw_proofs/src/lib.rs:25-26`](../net_raw_proofs/src/lib.rs#L25-L26 "capsule_lab_probe")),
checks how a captured frame reads, and checks that each SYN the probe builds passes the
admission of `net.raw`
([`userland/net_raw_proofs/src/tests/probe_tests/mod.rs:49-54`](../net_raw_proofs/src/tests/probe_tests/mod.rs#L49-L54 "the_probe_sends_what_net_raw_admits")).
The rest of the probe runs only in a booted lab image.
