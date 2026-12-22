# capsule_smp_stress

`smp_stress` is a stress test: it holds every core busy with the three kinds of wake the
scheduler must never lose, and says on the log whether one was lost
([`userland/capsule_smp_stress/Cargo.toml:3-6`](Cargo.toml#L3-L6 "smp_stress <seconds>")).
It has no heap: each line is built in a fixed 240-byte buffer, under the 256-byte limit of one
kernel debug line
([`userland/capsule_smp_stress/src/line.rs:17-21`](src/line.rs#L17-L21 "CAP")).

## Workers

`spawn_all` starts 16 threads, one `WorkerSeat` each so each has its own stack
([`userland/capsule_smp_stress/src/workers.rs:23-44`](src/workers.rs#L23-L44 "TOTAL")).

| Workers | What they do | A fault is | Source |
|---|---|---|---|
| 4 futex pairs, 8 threads | take turns moving a shared word, side 0 even to odd, side 1 back, each waking the other with `MFTK` and waiting with `MFTW` | a turn that comes back 1000 ms or more after the hand-off (`stalls`) | [`userland/capsule_smp_stress/src/pingpong.rs:27-55`](src/pingpong.rs#L27-L55 "PAIRS"), [`userland/capsule_smp_stress/src/futex.rs:27-38`](src/futex.rs#L27-L38 "MFTW") |
| 2 IPC pairs, 4 threads | side 0 sends an 8-byte sequence number to the `proc.<tid>` inbox of side 1, which sends it back | a reply 1000 ms or more late, or none within the 2000 ms wait (`stalls`) | [`userland/capsule_smp_stress/src/ipc_pair.rs:25-49`](src/ipc_pair.rs#L25-L49 "ipc_send_to_pid"), [`userland/capsule_smp_stress/src/ipc_reply.rs:30-51`](src/ipc_reply.rs#L30-L51 "TIMED_OUT") |
| 4 sleepers | timed sleeps of 1 to 7 ms, which only the tick sweep ends | a sleep that ends 50 ms or more past its deadline (`late`) | [`userland/capsule_smp_stress/src/sleeper.rs:25-43`](src/sleeper.rs#L25-L43 "1 + turn % 7") |

The thresholds are `STALL_MS = 1000`, `WAIT_TIMEOUT_MS = 2000` and `LATE_MS = 50`, all in ms
([`userland/capsule_smp_stress/src/stall.rs:24-38`](src/stall.rs#L24-L38 "LATE_MS")).
A negative answer from a futex, IPC or sleep call counts under `errors`; a timed-out futex wait
returns 0 and is not an error
([`userland/capsule_smp_stress/src/pingpong.rs:50-54`](src/pingpong.rs#L50-L54 "refusal, not a timeout"),
[`userland/capsule_smp_stress/src/ipc_reply.rs:47-50`](src/ipc_reply.rs#L47-L50 "Kind::Error")).
Times come from the monotonic uptime clock
([`userland/capsule_smp_stress/src/clock.rs:19-23`](src/clock.rs#L19-L23 "mk_uptime_ms")).

## A run, step by step

1. The run length is the first run of decimal digits in the arguments, in seconds; none, or 0,
   gives 3600 s
   ([`userland/capsule_smp_stress/src/args.rs:20-29`](src/args.rs#L20-L29 "DEFAULT_SECONDS"),
   [`userland/capsule_smp_stress/src/number.rs:20-28`](src/number.rs#L20-L28 "first_number")).
2. It prints a `start` line, then starts the workers; a worker the kernel refuses ends the run
   with `FAIL worker not started` and exit status 1
   ([`userland/capsule_smp_stress/src/run.rs:32-40`](src/run.rs#L32-L40 "spawn_all")).
3. It idles 1000 ms at a time and prints a progress line every 60000 ms until the time is up
   ([`userland/capsule_smp_stress/src/run.rs:26`](src/run.rs#L26 "REPORT_EVERY_MS"),
   [`userland/capsule_smp_stress/src/run.rs:41-53`](src/run.rs#L41-L53 "mk_idle_ms(1000)")).
4. It sets the stop flag and waits up to 6000 ms (three wait timeouts) for every worker to end
   ([`userland/capsule_smp_stress/src/run.rs:29`](src/run.rs#L29 "WIND_DOWN_MS"),
   [`userland/capsule_smp_stress/src/run.rs:68-74`](src/run.rs#L68-L74 "wind_down")).
5. It prints the verdict and exits 0 on a pass, 1 otherwise
   ([`userland/capsule_smp_stress/src/run.rs:54-64`](src/run.rs#L54-L64 "stall::verdict")).

## What it prints and how a run is judged

Every line starts with `[SMP-STRESS]`
([`userland/capsule_smp_stress/src/line.rs:29-33`](src/line.rs#L29-L33 "[SMP-STRESS]")):

```
[SMP-STRESS] start seconds=3600 threads=16
[SMP-STRESS] t_s=60 futex=... ipc=... sleeps=... stalls=0 late=0 errors=0 max_futex_ms=... max_ipc_ms=... max_sleep_over_ms=...
[SMP-STRESS] PASS ran_ms=... left=0 futex=... ...
```

([`userland/capsule_smp_stress/src/report.rs:23-54`](src/report.rs#L23-L54 "max_sleep_over_ms")).
`ran_ms` is the time measured from start to stop, not the time asked for; `left` is the number
of workers still running after the wind-down. The run passes when futex, IPC and sleep work each
moved at least once, `stalls`, `late` and `errors` are all 0, and `left` is 0
([`userland/capsule_smp_stress/src/stall.rs:40-48`](src/stall.rs#L40-L48 "verdict"),
[`userland/capsule_smp_stress/src/run.rs:58`](src/run.rs#L58 "left == 0")).
Lines go out through `debug_line`: to the Terminal that started it, and to the serial log when
the build grants Debug, where `log SMP-STRESS` finds them
([`userland/capsule_smp_stress/src/report.rs:17-18`](src/report.rs#L17-L18 "log SMP-STRESS"),
[`userland/capsule_smp_stress/src/report.rs:56-59`](src/report.rs#L56-L59 "debug_line")).
Not tested in this release.

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x19`, CoreExec, IPC and Memory: threads, IPC between them, and their
stacks; `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, for the copy of each line on the serial log
([`userland/capsule_smp_stress/Capsule.mk:15-19`](Capsule.mk#L15-L19 "CAPSULE_OPTIONAL_CAPS")).
No hardware, storage, network or filesystem bit. Service `service:5190:smp_stress`, reply
`reply:5191:endpoint.smp_stress.reply`
([`userland/capsule_smp_stress/Capsule.mk:13-14`](Capsule.mk#L13-L14 "CAPSULE_SERVICE_ENDPOINT")).

## Status in the build

Not part of any image. `mk/20-build.mk` does not include this `Capsule.mk`
([`docs/userland/README.md:76`](../../docs/userland/README.md#L76 "capsule_smp_stress")), and no
signed certificate for it is in `nonos-data/trust/capsules`. A capsule is signed with its own
publisher key, which the sign rule checks for before it signs
([`nonos-mk/capsule.mk:256-261`](../../nonos-mk/capsule.mk#L256-L261 "missing")). The
`Capsule.mk` names the kernel feature `nonos-capsule-smp-stress`
([`userland/capsule_smp_stress/Capsule.mk:11`](Capsule.mk#L11 "CAPSULE_FEATURE")), which the
root `Cargo.toml` does not yet declare, and there is no kernel mirror under `src/userspace`.
To wire it in once its key exists: add `include userland/capsule_smp_stress/Capsule.mk` beside
the `capsule_std_proof` line
([`mk/20-build.mk:685`](../../mk/20-build.mk#L685 "capsule_std_proof")), and the four
`/capsules/smp_stress.*` entries beside `std_proof` in `NONOS_STORE_DEMO_ENTRIES`
([`mk/40-boot-disk.mk:77-81`](../../mk/40-boot-disk.mk#L77-L81 "std_proof")).

## Host proofs

`userland/smp_stress_proofs` mounts `line.rs`, `number.rs` and `stall.rs` by path and checks what
counts as a fault, the verdict, the run length and the printed lines
([`userland/smp_stress_proofs/src/lib.rs:19-24`](../smp_stress_proofs/src/lib.rs#L19-L24 "capsule_smp_stress")).
No thread runs there; the stress itself runs only on an image with the capsule.
