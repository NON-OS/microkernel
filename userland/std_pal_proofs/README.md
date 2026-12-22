# std_pal_proofs

Host proofs for the NONOS platform layer of the std toolchain ([nonos-std](../../toolchain/nonos-std/README.md)) and for the thread entry of [libc](../libc/README.md). The thread trampolines are entered on a fresh stack the way the kernel enters a spawned thread ([`enter.rs`](src/enter.rs#L2 "running")), and the std rules for spawn refusals, `PATH` search, start directory, waits and file-service replies run against the kernel and capsule source they depend on. No crate depends on it; std cites it as the holder of its search and refusal rules ([search.rs](../../toolchain/nonos-std/sys/process/nonos/search.rs#L21 "std_pal_proofs")).

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `toolchain/nonos-std/sys` (13 files) | [`lib.rs:10`](src/lib.rs#L10 "name_map"), [`lib.rs:13`](src/lib.rs#L13 "thread_regs"), [`lib.rs:17`](src/lib.rs#L17 "search") and 10 more |
| `userland/capsule_spawn_proof` (4 files) | [`lib.rs:37`](src/lib.rs#L37 "store"), [`lib.rs:44`](src/lib.rs#L44 "copy_verdict"), [`lib.rs:49`](src/lib.rs#L49 "datagram_refusal"), [`lib.rs:54`](src/lib.rs#L54 "overflow_verdict") |
| `userland/capsule_vfs` (2 files) | [`server.rs:4`](tests/vfs_stat/server.rs#L4 "encode"), [`server.rs:6`](tests/vfs_stat/server.rs#L6 "stat") |
| `userland/libc` (1 file) | [`userland/std_pal_proofs/src/lib.rs:62`](src/lib.rs#L62 "entry") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "registers") | Mounts the std, libc and spawn-proof files and declares the tests |
| [`enter.rs`](src/enter.rs#L2 "running") | The kernel side of a thread spawn played on Linux: jump to the entry on a bare stack, end with the bare exit |
| [`support.rs`](tests/vfs_open/support.rs#L2 "descriptor"), [`server.rs`](tests/vfs_stat/server.rs#L2 "Produce") | File-service fixtures: a local descriptor table, and stat replies made by the real `capsule_vfs` handler and encoder |

## What it proves

- [`trampoline_tests.rs`](src/trampoline_tests.rs#L2 "trampoline") (2 tests): the std trampoline calls the function with its argument on the new stack, aligned as each calling convention wants
- [`libc_entry_tests.rs`](src/libc_entry_tests.rs#L2 "trampoline") (1 test): the libc worker trampoline runs its job with its argument, then ends the thread through `mk_exit`
- [`tls_tests.rs`](src/tls_tests.rs#L2 "pointer") (3 tests): the thread pointer read finds the word the thread pointer names, including a planted self pointer
- [`refusal_tests.rs`](src/refusal_tests.rs#L2 "MkProcSpawn") (3 tests): every errno `MkProcSpawn` answers, read from the kernel source, has a fixed line of its own in std
- [`refusal_arms_tests.rs`](src/refusal_arms_tests.rs#L2 "errno") (2 tests): the line of an errno covers every load error the kernel answers with it, so EACCES is not told as a refused proof alone
- [`search_tests.rs`](src/search_tests.rs#L2 "program") (3 tests): a bare name is found in `PATH` as a shell finds it; an empty entry is never the working directory
- [`start_dir_tests.rs`](src/start_dir_tests.rs#L2 "start_dir") (5 tests): a rooted start with no `cwd=` starts in its root, a `cwd=` wins, and a failed `MkFileRoot` leaves the start in `/`
- [`waits_tests.rs`](src/waits_tests.rs#L2 "monotonic") (7 tests): a sleep and a timed futex wait end by the monotonic clock, never early and never hung on a refused clock
- [`name_map_tests.rs`](src/name_map_tests.rs#L2 "addresses") (5 tests): names off Direct get addresses in 240.0.0.0/8, one per name for the life of the process, never one for two names
- [`launcher_store_tests.rs`](src/launcher_store_tests.rs#L2 "spawn_proof") (8 tests): the spawn proof launcher waits for its image and names what is missing when the wait ends without it
- [`copy_verdict_tests.rs`](src/copy_verdict_tests.rs#L17 "copy form") (3 tests): the copy form check reads EACCES from the kind and the line std gives for -13 alone, and each line names the exact or the flipped copy
- [`datagram_refusal_tests.rs`](src/datagram_refusal_tests.rs#L17 "datagram") (2 tests): a send_to refused ENOTCONN at once off Direct is a SKIP that says why; a slow refusal or another error fails
- [`overflow_verdict_tests.rs`](src/overflow_verdict_tests.rs#L17 "stack guard") (3 tests): a SIGSEGV end of the overflow child passes only after its thread said its stack was spent
- [`vfs_call_reply.rs`](tests/vfs_call_reply.rs#L2 "complete") (3 tests): a file call checks the complete reply before taking the status
- [`vfs_exists.rs`](tests/vfs_exists.rs#L2 "distinguish") (5 tests): an existence check tells absence from refusal, transport failure and malformed metadata
- [`vfs_open_reply.rs`](tests/vfs_open_reply.rs#L2 "descriptor") (3 tests): an open installs a descriptor only after one whole VFS handle arrives
- [`vfs_read_reply.rs`](tests/vfs_read_reply.rs#L2 "standard") (3 tests): a read reply larger than the buffer or the transfer limit is refused before any copy
- [`vfs_write_reply.rs`](tests/vfs_write_reply.rs#L2 "standard") (3 tests): a write count that is missing, short, too large or followed by extra bytes is refused

## Run it

```sh
cargo test --manifest-path userland/std_pal_proofs/Cargo.toml
```

Run here on 2026-12-22 with `--offline` and a scratch `CARGO_TARGET_DIR`: 86 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

The CI job [`ci-every-arch-proofs`](../../.github/workflows/ci-every-arch-proofs.yml#L55 "working-directory: userland/std_pal_proofs") also runs this crate on aarch64 and riscv64 under qemu-user, so the trampolines and thread pointer reads execute on each architecture.

## Limits

- Threads here are Linux threads entered by `enter.rs`; the real kernel spawn path, scheduler and futex are not exercised.
- The file-service tests check reply parsing and refusal; they do not run `capsule_vfs` as a capsule or reach a disk.
- Only std and libc code that is mounted is covered; the rest of the platform layer is listed in the [nonos-std](../../toolchain/nonos-std/README.md) table, not proved here.
