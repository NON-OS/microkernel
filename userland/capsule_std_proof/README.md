# capsule_std_proof

`std_proof` is a proof-of-concept program written against unmodified Rust `std`: it shows that
the NONOS std platform layer works inside the system call boundary. It uses the crates.io crates
`serde_json` and `base64` with no source edits, then checks threads, a large allocation, file
I/O, file creation as a lock, file times, advisory locks and seeded randomness, one PASS or FAIL
line each
([`userland/capsule_std_proof/src/main.rs:1-9`](src/main.rs#L1-L9 "Unmodified-std app"),
[`userland/capsule_std_proof/Cargo.toml:14-16`](Cargo.toml#L14-L16 "serde_json")).
It is built with `CAPSULE_BUILD_STD := std,panic_abort`
([`userland/capsule_std_proof/Capsule.mk:7`](Capsule.mk#L7 "CAPSULE_BUILD_STD")). The std
layer is described in [libc and the Rust runtimes](../../docs/userland/libc.md).

## What it does

1. Reads the first argument as a JSON document, or uses a built-in sample of three records with
   amounts 40, 65 and 95; text that is not JSON prints `std_proof: not valid JSON (...)` and ends
   the run
   ([`userland/capsule_std_proof/src/main.rs:26-38`](src/main.rs#L26-L38 "SAMPLE")).
2. Prints the `service` field, the record count, the sum and maximum of `amount`, and the first
   44 characters of the base64 of the document
   ([`userland/capsule_std_proof/src/main.rs:40-52`](src/main.rs#L40-L52 "digest")).
3. Runs the checks below in order and ends with `NONOS STD PROOF DONE`
   ([`userland/capsule_std_proof/src/main.rs:54-74`](src/main.rs#L54-L74 "NONOS STD PROOF DONE")).

| Check | What it does | Passes when | Source |
|---|---|---|---|
| `threads` | 3 named threads add 1000 each to a `Mutex` counter, sleep 2 ms, report on an `mpsc` channel, and are joined | counter is 3000 and the channel gave `[1, 2, 3]` | [`userland/capsule_std_proof/src/main.rs:81-118`](src/main.rs#L81-L118 "prove_threads") |
| `alloc` | reserves 256 MiB in one allocation and writes one byte in each 4096-byte page | every page reads its byte back | [`userland/capsule_std_proof/src/big_alloc.rs:20-38`](src/big_alloc.rs#L20-L38 "256 * MIB") |
| `file` | writes 4096 bytes to `/tmp/std_proof.bin`, seeks to 1000, reads 16 bytes, reads the file back, removes it | all bytes match | [`userland/capsule_std_proof/src/file_io.rs:23-45`](src/file_io.rs#L23-L45 "SeekFrom::Start(1000)") |
| `exclusive` | 50 rounds of two threads racing `create_new` on `/tmp/std_proof.lock` | one winner a round, its byte intact | [`userland/capsule_std_proof/src/exclusive.rs:26-67`](src/exclusive.rs#L26-L67 "create_new") |
| `times` | sets accessed and modified on `/tmp/std_proof.times`, then modified alone, then writes | times read back to the millisecond, a write moves modified and never created | [`userland/capsule_std_proof/src/times.rs:25-55`](src/times.rs#L25-L55 "set_times") |
| `locks` | shared, exclusive and blocking locks on two handles of `/tmp/std_proof.locks`, then a `try_clone` | the blocked lock waits at least 40 ms of the 50 ms hold; the copy reads `456789` after its original sought to 4 | [`userland/capsule_std_proof/src/locks.rs:27-67`](src/locks.rs#L27-L67 "try_clone") |
| `random` | four `RandomState` hashers hash one value | all four results differ | [`userland/capsule_std_proof/src/random.rs:24-31`](src/random.rs#L24-L31 "RandomState") |

## What it prints and how a run is judged

A run passes when every check line reads `NONOS std proof PASS <name>: <detail>` and the last line
is `NONOS STD PROOF DONE`; a failed check prints `FAIL` with its reason and the run goes on
([`userland/capsule_std_proof/src/main.rs:67-72`](src/main.rs#L67-L72 "NONOS std proof PASS")).
`println!` output reaches the `proc.<pid>` inbox the Terminal drains, with or without Debug;
Debug adds a copy on the serial line
([`userland/capsule_std_proof/Capsule.mk:18-24`](Capsule.mk#L18-L24 "proc.<pid>")).

A screenshot of a booted run on 25 October 2026 shows `install std_proof` in the Terminal with
the sample results (3 records, sum 200, max 95) and PASS lines for threads, alloc, file and
random, then `NONOS STD PROOF DONE`
([`docs/release-evidence/0.9.3/ksec-windows/egui_proof_1080p.png`](../../docs/release-evidence/0.9.3/ksec-windows/egui_proof_1080p.png),
[`docs/release-evidence/0.9.3/ksec-windows/README.md:1`](../../docs/release-evidence/0.9.3/ksec-windows/README.md#L1 "25 October 2026")).
The screenshot holds no `exclusive`, `times` or `locks` line, so no booted run of those three is
shown in the tree.

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x59`: CoreExec, IPC, Memory and FileSystem. FileSystem is for the
file checks, whose `std::fs` calls go to the vfs. `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, which
only a build that compiles `capsule-serial-debug` grants
([`userland/capsule_std_proof/Capsule.mk:18-27`](Capsule.mk#L18-L27 "CAPSULE_OPTIONAL_CAPS")).
No hardware, raw storage or network bit. Declared IPC peers: `net.dns`, `net.sockets` and
`vfs_pool`
([`userland/capsule_std_proof/Capsule.mk:30`](Capsule.mk#L30 "CAPSULE_IPC_PEERS")).
Service `service:4502:std_proof`, reply `reply:4503:endpoint.std_proof.reply`
([`userland/capsule_std_proof/Capsule.mk:16-17`](Capsule.mk#L16-L17 "CAPSULE_SERVICE_ENDPOINT")).
The header of `Capsule.mk` also names a process-local env and a TCP socket; `main.rs` runs no
check of either
([`userland/capsule_std_proof/Capsule.mk:1-5`](Capsule.mk#L1-L5 "TCP socket")).

## Build and image

| Item | Value | Source |
|---|---|---|
| Release profile | `opt-level = "z"`, LTO, one codegen unit, abort on panic, stripped | [`userland/capsule_std_proof/Cargo.toml:18-24`](Cargo.toml#L18-L24 "profile.release") |
| Make include | the top-level build reads its `Capsule.mk` | [`mk/20-build.mk:689`](../../mk/20-build.mk#L689 "capsule_std_proof") |
| Store | `/capsules/std_proof.*`, first in `NONOS_STORE_DEMO_ENTRIES` | [`mk/40-boot-disk.mk:87-91`](../../mk/40-boot-disk.mk#L87-L91 "std_proof") |
| Terminal | a bare `std_proof` runs it from the store through the installer, as `install std_proof` does | [`userland/capsule_terminal/src/jobs/classify_tool.rs:29-31`](../capsule_terminal/src/jobs/classify_tool.rs#L29-L31 "std_proof") |
| Kernel feature | `nonos-capsule-std-proof` embeds it and spawns it at boot with boot-log prefix `STD-PROOF`; no profile turns it on | [`Cargo.toml:148`](../../Cargo.toml#L148 "nonos-capsule-std-proof"), [`src/userspace/init/entry.rs:71-77`](../../src/userspace/init/entry.rs#L71-L77 "STD-PROOF") |
| Kernel mirror | requests CoreExec, IPC, Memory, FileSystem and `serial_debug_cap()` | [`src/userspace/capsule_std_proof/spawn.rs:51-55`](../../src/userspace/capsule_std_proof/spawn.rs#L51-L55 "serial_debug_cap") |

There is no host test crate for this capsule; its checks run only on NONOS.
