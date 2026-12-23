# The Linux personality

The Linux personality, `userland/capsule_linux`, runs unmodified Linux programs as guests: the kernel hands each Linux system call to the capsule, which answers it while the guest holds no capability. 0.9.4 closes the list of calls: no x86_64 call is left unserved, each one is either served or refused by name with its reason. It adds AArch64 guests, a network grant the kernel decides from facts in place of a network role, programs proved from the packages drive at `/pkg`, files larger than one pack, and a rollback floor on package indexes.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    G[Linux guest x86_64 or arm64]:::ring3
    K[kernel foreign trap]:::ring0
    A[arm64 call table]:::ring3
    L[capsule_linux serve]:::ring3
    R[refused by name]:::refused
    D[packages drive /pkg]:::trusted
    P[MkDriveProof]:::ring0
    F[MkFamilyFact]:::ring0
    N[net.anon or net.socks5 front]:::ring3
    I[signed package index]:::trusted
    G -->|syscall number and registers| K
    K -->|ForeignFrame| A
    A -->|x86_64 number| L
    L -->|errno and reason| R
    D -->|program bytes| P
    P -->|admitted or refused| L
    L -->|first stream of the family| N
    N -->|family pid| F
    F -->|measurements, generation, argv| N
    I -->|index age above the floor| L
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Calls served then and now

`python3 tools/nonos-linux-coverage` reads only the source and counts against the 373 calls of `userland/capsule_linux/abi/x86_64-syscalls.txt`. Run by the tool on main against the tree of the tag v0.9.3.5 (`--root`, same denominator), it gives:

| Tree | Served | Refused on purpose | Unserved |
|---|---|---|---|
| v0.9.3.5 | 226 (60.6%) | 17 | 130 |
| main | 256 (68.6%) | 117 | 0 |

The baseline the `static-abi` check holds rose from 107 to 256 ([`scripts/baselines/linux-syscalls.txt:1`](../../../scripts/baselines/linux-syscalls.txt#L1 "256")).

- **Refusals said as decisions.** Three tables name each refused call with its errno and why: calls the isolation model of NONOS decides ([`refused_own.rs:30`](../../../userland/capsule_linux/src/linux/serve/refused_own.rs#L30 "REFUSED")), calls Linux itself answers `ENOSYS` on x86_64 ([`refused_gone.rs:23`](../../../userland/capsule_linux/src/linux/serve/refused_gone.rs#L23 "GONE")), and calls of features this kernel lacks or that Linux added after 6.1 ([`refused_absent.rs:24`](../../../userland/capsule_linux/src/linux/serve/refused_absent.rs#L24 "ABSENT")). `splice`, `tee` and `vmsplice` answer `ENOSYS` so Go and Rust std fall back to read and write ([`refused_own.rs:68`](../../../userland/capsule_linux/src/linux/serve/refused_own.rs#L68 "splice")); `process_mrelease` answers `EPERM` ([`refused_own.rs:34`](../../../userland/capsule_linux/src/linux/serve/refused_own.rs#L34 "process_mrelease")).
- **futex2 and futex_waitv.** `futex_wake`, `futex_wait` and `futex_requeue` share the waits of `futex` ([`futex2.rs:34`](../../../userland/capsule_linux/src/linux/call/futex/futex2.rs#L34 "futex_wake")); `futex_waitv` parks one thread on up to 128 words ([`waitv.rs:33`](../../../userland/capsule_linux/src/linux/call/futex/waitv.rs#L33 "futex_waitv")).
- **Memory calls.** Protection keys give out no key: `pkey_alloc` answers `ENOSPC` ([`pkey.rs:33`](../../../userland/capsule_linux/src/linux/call/mem/pkey.rs#L33 "pkey_alloc")). The NUMA calls answer for one node, node 0 ([`numa_move.rs:31`](../../../userland/capsule_linux/src/linux/call/mem/numa_move.rs#L31 "set_mempolicy_home_node")). `process_madvise` advises the caller alone ([`remote.rs:29`](../../../userland/capsule_linux/src/linux/call/mem/remote.rs#L29 "process_madvise")). A freed range is offered again to the next mapping that fits, as Linux does ([`map_reuse.rs:45`](../../../userland/capsule_linux/src/linux/call/mem/map_reuse.rs#L45 "take")).
- **Process and file calls.** `execveat` ([`exec_at.rs:25`](../../../userland/capsule_linux/src/linux/call/spawn/exec_at.rs#L25 "execveat")), `pidfd_open` for any process of the family ([`open.rs:27`](../../../userland/capsule_linux/src/linux/call/spawn/pidfd/open.rs#L27 "open")), `sched_setattr` and `sched_getattr` over the nice value ([`attr.rs:35`](../../../userland/capsule_linux/src/linux/call/sched/attr.rs#L35 "sched_setattr")), `ioprio_get` and `ioprio_set` ([`ioprio.rs:38`](../../../userland/capsule_linux/src/linux/call/process/ids/ioprio.rs#L38 "KEPT")), `fchmodat2` ([`perms_at2.rs:29`](../../../userland/capsule_linux/src/linux/file/meta/perms_at2.rs#L29 "fchmodat2")), `sync_file_range` ([`sync_range.rs:27`](../../../userland/capsule_linux/src/linux/file/sync_range.rs#L27 "writes")), the old `getdents` record ([`dirent_old.rs:32`](../../../userland/capsule_linux/src/linux/file/dirent_old.rs#L32 "encode_old")), `futimesat` ([`timeval.rs:23`](../../../userland/capsule_linux/src/linux/file/owner/timeval.rs#L23 "timeval_ms")), `readahead` as a hint ([`ahead.rs:25`](../../../userland/capsule_linux/src/linux/file/calls/size/ahead.rs#L25 "readahead_answer")), and `adjtimex` and `clock_adjtime`, which read the clock and refuse every change ([`timex.rs:30`](../../../userland/capsule_linux/src/linux/call/timex.rs#L30 "TIMEX_LEN")).
- **Sequenced packet socket pairs**: whole records between the two ends of a Unix pair ([`seqpacket.rs:34`](../../../userland/capsule_linux/src/linux/net/sock/seqpacket.rs#L34 "send_packet")).
- **openat2 as Linux reads it.** The `open_how` size, the `RESOLVE_` bits and the flags Linux refuses ([`rules.rs:26`](../../../userland/capsule_linux/src/linux/file/calls/openat2/rules.rs#L26 "OPEN_HOW")); the path walk follows at most 40 links and is bounded in length, so one call cannot run for seconds ([`walk_core.rs:32`](../../../userland/capsule_linux/src/linux/file/walk/walk_core.rs#L32 "MAX_HOPS")).
- **The toolchain call list.** `tools/nonos-linux-toolchain-calls` traced cargo, clang, gcc, clang++ with lld and go under strace; the 88 calls they made are kept as a list every one of which must be served ([`toolchain-calls.txt:1`](../../../userland/capsule_linux/abi/toolchain-calls.txt#L1 "A2.0")).

### AArch64 guests

An arm64 guest call is mapped to its x86_64 counterpart and served by the same code; one with no counterpart is `ENOSYS` ([`lookup.rs:23`](../../../userland/capsule_linux/src/linux/abi/arm64/lookup.rs#L23 "to_x86_64"), [`arch_call.rs:10`](../../../userland/capsule_linux/src/linux/serve/arch_call.rs#L10 "served")). Signals reach an arm64 guest through the `rt_sigframe` layout of arm64 Linux, built and read back ([`sigframe_arm64.rs:23`](../../../userland/capsule_linux/src/linux/call/sigframe_arm64.rs#L23 "WORDS")).

### The box and its network grant

The personality no longer restarts in a role that holds Network. When a guest family opens its first stream, the front (`net.anon` or `net.socks5`) decides the grant from what the kernel reports through one new call, `MkFamilyFact`: whether a digest is among the measurements of the family, its generation and its argv as set at spawn ([`family_fact/mod.rs:47`](../../../src/syscall/microkernel/family_fact/mod.rs#L47 "sys_family_fact")). The decision is the crate `linux_net_grant`, by box when the armed box names a destination, else by the policy of the program ([`decide.rs:31`](../../../userland/linux_net_grant/src/decide.rs#L31 "decide")). The personality asks once a run and keeps the answer ([`grant/ask.rs:35`](../../../userland/capsule_linux/src/linux/net/grant/ask.rs#L35 "Front")); with no grant a stream fails with a stated reason ([`grant/mod.rs:32`](../../../userland/capsule_linux/src/linux/net/grant/mod.rs#L32 "NOT_GRANTED")). A box naming destinations now runs in the same terminal role as any other ([`terminal_run.rs:25`](../../../userland/capsule_linux/src/linux/boxed/terminal_run.rs#L25 "for_terminal")). A policy is vouched for under its own signing domain ([`vouch.rs:35`](../../../userland/nonos_linux_policy/src/vouch.rs#L35 "VOUCH_DOMAIN")).

The box rules are modelled in Lean: a folder a box accepts lies under one of the folders of the run, strict leaves only `/tmp`, and no box mask grants FILES_USER ([`BoxRules.lean:54`](../../../formal/Formal/Agent/BoxRules.lean#L54 "strict_tmp")); the extracted Rust write check is shown to be the model check ([`BoxRulesRefinement.lean:99`](../../../verification/extraction/lean/NonosExtraction/BoxRulesRefinement.lean#L99 "rust_write_own")).

### Programs from the packages drive

A Linux program sees the read-only packages drive at `/pkg` ([`root.rs:84`](../../../userland/capsule_linux/src/linux/file/root.rs#L84 "is_pkg")). A program there is admitted only on the proof of the kernel itself, `MkDriveProof`, which reads it through the drive the kernel kept at boot ([`attest_drive.rs:28`](../../../userland/capsule_linux/src/linux/attest_drive.rs#L28 "verify")). Accepted proofs are kept for the life of the guest family, so a library mapped by every process is proved once ([`attest_seen.rs:42`](../../../userland/capsule_linux/src/linux/attest_seen.rs#L42 "known")).

### Installs and the file store

- **Files larger than a pack.** Version 3 packs of `nonos_linux_pack` hold a file in pieces ([`format.rs:31`](../../../userland/nonos_linux_pack/src/format.rs#L31 "VERSION_V3")); the personality joins the pieces of a family into one whole before it serves any of it ([`pieces.rs:40`](../../../userland/capsule_linux/src/linux/file/store/pack/pieces.rs#L40 "of")), and an image member tar carries each piece in a pax record ([`tar_piece.rs:25`](../../../userland/capsule_linux/src/linux/install/tar_piece.rs#L25 "KEY")).
- **Rollback floor on indexes.** A signed index older than one already taken is refused (NKA-2026-120) ([`index_age.rs:26`](../../../userland/capsule_linux/src/linux/install/index_age.rs#L26 "admit")); the newest age is kept per suite or branch ([`floor.rs:29`](../../../userland/capsule_linux/src/linux/install/record/floor.rs#L29 "MARK")).
- **Larger programs.** Programs and libraries up to 256 MiB install and map, enough for the LLVM shared library ([`userland/capsule_linux/src/linux/program_max.rs:27`](../../../userland/capsule_linux/src/linux/program_max.rs#L27 "PROGRAM_MAX")).
- **Shared checked pages.** Pages of packed files already read and checked are kept, up to 96 MiB, for every descriptor that opens the same file ([`page_shelf.rs:28`](../../../userland/capsule_linux/src/linux/file/store/page_shelf.rs#L28 "BUDGET")).
- **GTK caches only where wanted.** A program that links neither GTK nor gdk-pixbuf, a Qt program for one, starts without them being built ([`needs.rs:38`](../../../userland/capsule_linux/src/linux/gtk_prep/needs.rs#L38 "wanted")).
- **Launch timing.** One `[LINUX-TIME] start` line at the end of a run gives when the launch reached each stage, and names nothing ([`start_time/mod.rs:35`](../../../userland/capsule_linux/src/linux/start_time/mod.rs#L35 "AT")).

### Proofs and fuzzing

`capsule_linux_proofs` gains fuzz targets for futex calls, `openat2`, the path walk and the `/proc` files ([`openat2.rs:32`](../../../userland/capsule_linux_proofs/fuzz/fuzz_targets/openat2.rs#L32 "fuzz_target"), [`path_walk.rs:39`](../../../userland/capsule_linux_proofs/fuzz/fuzz_targets/path_walk.rs#L39 "fuzz_target"), [`proc_files.rs:36`](../../../userland/capsule_linux_proofs/fuzz/fuzz_targets/proc_files.rs#L36 "fuzz_target")), with the slow `openat2` units kept as regressions.

## Changed

- The network roles `app.linux.term.net` and `app.linux.run.net` and the respawn into them are gone; the personality never holds Network ([`network-grant.md:1`](../../../userland/capsule_linux/design/network-grant.md#L1 "Network")).
- Wayland and pty: the code was split into smaller files, the window buffers into `scene_buffers` ([`userland/capsule_linux/src/linux/wayland/mod.rs:54`](../../../userland/capsule_linux/src/linux/wayland/mod.rs#L54 "scene_buffers")); no behaviour change is in the tree diff since 0.9.3.5.

## Status and limits

- **A2.0** built (256 of 373); **O-R13** open: the 88 toolchain calls are served, the calls of the musl toolchains on the packages drive are named only by a booted run, not yet shown.
- **O-L1** open (200 packages and their suites), **O-L2** open (Wayland applications in a City window), **O-L3** open (aarch64 Linux binaries on the M5), **O-L4** open (every escape from the box refused in the attack suite).
- **S2** failing: the linux lane of `make selftest` reached its time bound before the personality escape probes (fs, memory, raw syscall) ran.
- **O-K12** open: a `/pkg` program admitted on the kernel drive proof on a booted image.
- **F-16** partial: `folder` and `parse` of the box are not proved of the Rust; the walk is not modelled.
- **C-2** built: one box per agent with its worktree alone.

## Check it yourself

```sh
python3 tools/nonos-linux-coverage --list --needed userland/capsule_linux/abi/toolchain-calls.txt
cargo test --manifest-path userland/capsule_linux_proofs/Cargo.toml
cargo test --manifest-path userland/linux_net_grant/Cargo.toml
cargo test --manifest-path userland/nonos_linux_pack/Cargo.toml
make selftest
```
