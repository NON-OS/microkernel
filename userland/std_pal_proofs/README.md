# std_pal_proofs

Host proofs for the NONOS platform layer of the std toolchain ([nonos-std](../../toolchain/nonos-std/README.md)) and for the thread entry of [libc](../libc/README.md). The thread trampolines are entered on a fresh stack the way the kernel enters a spawned thread ([`enter.rs`](src/enter.rs#L2 "running")), and the std rules for spawn refusals, `PATH` search, start directory, waits, file-service replies and symbolic links run against the kernel and capsule source they depend on. No crate depends on it; std cites it as the holder of its search and refusal rules ([search.rs](../../toolchain/nonos-std/sys/process/nonos/search.rs#L21 "std_pal_proofs")).

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `toolchain/nonos-std/sys` (36 files: 18 from `src`, 18 from `tests`) | [`userland/std_pal_proofs/src/lib.rs:13`](src/lib.rs#L13 "name_map"), [`userland/std_pal_proofs/src/lib.rs:16`](src/lib.rs#L16 "thread_regs"), [`userland/std_pal_proofs/src/lib.rs:19`](src/lib.rs#L19 "search"), [`vfs_links.rs:22`](tests/vfs_links.rs#L22 "links.rs"), [`vfs_canonicalize.rs:12`](tests/vfs_canonicalize.rs#L12 "canon_walk.rs") and 23 more |
| `userland/capsule_spawn_proof` (4 files) | [`lib.rs:37`](src/lib.rs#L37 "store"), [`userland/std_pal_proofs/src/lib.rs:43`](src/lib.rs#L43 "copy_verdict"), [`userland/std_pal_proofs/src/lib.rs:48`](src/lib.rs#L48 "datagram_refusal"), [`userland/std_pal_proofs/src/lib.rs:53`](src/lib.rs#L53 "overflow_verdict") |
| `userland/capsule_vfs` (25 files) | [`server.rs:4`](tests/vfs_stat/server.rs#L4 "encode"), [`server.rs:6`](tests/vfs_stat/server.rs#L6 "stat"), [`server.rs:7`](tests/vfs_links/server.rs#L7 "handlers/links.rs"), [`store.rs:10`](tests/vfs_links/store.rs#L10 "fdtable/links.rs"), [`store.rs:15`](tests/vfs_links/store.rs#L15 "tool_trees.rs") and 20 more |
| `userland/libc` (1 file) | [`userland/std_pal_proofs/src/lib.rs:62`](src/lib.rs#L62 "entry") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "registers") | Mounts the std, libc and spawn-proof files and declares the tests |
| [`enter.rs`](src/enter.rs#L2 "running") | The kernel side of a thread spawn played on Linux: jump to the entry on a bare stack, end with the bare exit |
| [`support.rs`](tests/vfs_open/support.rs#L2 "descriptor"), [`server.rs`](tests/vfs_stat/server.rs#L2 "Produce") | File-service fixtures: a local descriptor table, and stat replies made by the real `capsule_vfs` handler and encoder |
| [`server.rs`](tests/vfs_links/server.rs#L2 "link handlers"), [`store.rs`](tests/vfs_links/store.rs#L2 "link store"), [`transport.rs`](tests/vfs_links/transport.rs#L2 "IPC call replaced") | The link handlers and link store of `capsule_vfs` as shipped over a small table of files, reached by std through the shipped path body and errno map |
| [`server.rs`](tests/vfs_readdir/server.rs#L2 "list handler"), [`store.rs`](tests/vfs_readdir/store.rs#L2 "listing store"), [`types.rs`](tests/vfs_readdir/types.rs#L2 "table of files"), [`transport.rs`](tests/vfs_readdir/transport.rs#L2 "IPC call of std replaced") | The list handler, its wire types and the listing store of `capsule_vfs` as shipped, reached by std through the shipped path body and errno map |
| [`model.rs`](tests/vfs_canonicalize/model.rs#L2 "canonicalize meets it"), [`store.rs`](tests/vfs_remove_tree/store.rs#L2 "remove_dir_all") | Models of the file service: links followed for their maker alone, a rooted caller refused readlink, and a tree a listing follows a link into |
| [`sys.rs`](tests/vfs_canon_store/sys.rs#L2 "reaches of the file service") | What `canonicalize` reaches as the tool at the run root: its root, an empty working directory and a stat that does not follow, over the link store as shipped |

## What it proves

- [`trampoline_tests.rs`](src/trampoline_tests.rs#L2 "trampoline") (2 tests): the std trampoline calls the function with its argument on the new stack, aligned as each calling convention wants
- [`libc_entry_tests.rs`](src/libc_entry_tests.rs#L2 "trampoline") (1 test): the libc worker trampoline runs its job with its argument, then ends the thread through `mk_exit`
- [`tls_tests.rs`](src/tls_tests.rs#L2 "pointer") (3 tests): the thread pointer read finds the word the thread pointer names, including a planted self pointer
- [`errno_tests.rs`](src/sys/process/errno_tests.rs#L2 "errno") (3 tests): every errno `MkProcSpawn` answers, read from the kernel source, and every errno `abi/syscalls.toml` names, is the raw OS error std returns, of the kind Linux gives it; a code past the errno range says what refused
- [`refusal_tests.rs`](src/sys/process/refusal_tests.rs#L2 "refuses") (2 tests): what std refuses beside a process call, no `ProcessSpawn`, a start header past its limit and a wait on no child, is the raw EPERM, E2BIG or ECHILD that `abi/syscalls.toml` names, and no process source makes those kinds from a kind alone
- [`search_tests.rs`](src/search_tests.rs#L2 "program") (3 tests): a bare name is found in `PATH` as a shell finds it; an empty entry is never the working directory
- [`start_dir_tests.rs`](src/start_dir_tests.rs#L2 "start_dir") (5 tests): a rooted start with no `cwd=` starts in its root, a `cwd=` wins, and a failed `MkFileRoot` leaves the start in `/`
- [`waits_tests.rs`](src/waits_tests.rs#L2 "monotonic") (7 tests): a sleep and a timed futex wait end by the monotonic clock, never early and never hung on a refused clock
- [`name_map_tests.rs`](src/name_map_tests.rs#L2 "addresses") (5 tests): names off Direct get addresses in 240.0.0.0/8, one per name for the life of the process, never one for two names
- [`launcher_store_tests.rs`](src/launcher_store_tests.rs#L2 "spawn_proof") (8 tests): the spawn proof launcher waits for its image and names what is missing when the wait ends without it
- [`copy_verdict_tests.rs`](src/copy_verdict_tests.rs#L17 "copy form") (3 tests): the copy form check reads EACCES from the raw OS error std gives for -13 alone, never EPERM, and each line names the exact or the flipped copy
- [`datagram_refusal_tests.rs`](src/datagram_refusal_tests.rs#L17 "datagram") (2 tests): a send_to refused ENOTCONN at once off Direct is a SKIP that says why; a slow refusal or another error fails
- [`overflow_verdict_tests.rs`](src/overflow_verdict_tests.rs#L17 "stack guard") (3 tests): a SIGSEGV end of the overflow child passes only after its thread said its stack was spent
- [`net_lapse_tests.rs`](src/net_lapse_tests.rs#L2 "lapsed") (2 tests): a lapsed deadline is ETIMEDOUT and nothing ready on a nonblocking socket EAGAIN, in std and the socket2 of NONOS alike, and no net source of either makes one from a kind alone
- [`dns_gai_tests.rs`](src/dns_gai_tests.rs#L2 "net.dns") (4 tests): every net.dns status is the getaddrinfo failure `abi/services.toml` names for it, in the words std on Linux uses with the `gai_strerror` text of the host; a lookup never answered is EAI_AGAIN, an answer too short for an address EAI_FAIL, and a name std on Linux refuses before a lookup is refused alike
- [`vfs_call_reply.rs`](tests/vfs_call_reply.rs#L2 "complete") (4 tests): a file call checks the complete reply before taking the status, and carries request flags the reply must echo
- [`vfs_exists.rs`](tests/vfs_exists.rs#L2 "distinguish") (7 tests): an existence check tells absence from refusal, transport failure and malformed metadata; `lstat` reports a link where `stat` follows it; with no file root a refusal stays a refusal
- [`vfs_err_kinds.rs`](tests/vfs_err_kinds.rs#L2 "refusal") (3 tests): each errno of the file service is the raw OS error and reads as the kind the unix std decodes it to, EPERM, EROFS, ENAMETOOLONG and ELOOP among them; EUCLEAN is EIO, and a status that is no errno is Other
- [`vfs_create_dir_all.rs`](tests/vfs_create_dir_all.rs#L2 "rooted caller") (6 tests): `create_dir_all` of std, for a caller rooted below `/tmp`, walks past every folder at or above its root and makes the rest, while a folder beside the root or a refusal below it stays refused and an answer of the file service wins
- [`os_error_tests.rs`](src/os_error_tests.rs#L2 "errno") (3 tests): every errno decodes and is worded as on Linux, and every errno `abi/syscalls.toml` and `abi/services.toml` name has its Linux number in std
- [`vfs_links.rs`](tests/vfs_links.rs#L2 "Symbolic links") (9 tests): `symlink` and `read_link` send what the shipped handlers parse; a link outside `/tmp` or in a tool tree, over a name, under a missing or file parent, or read by another process is refused by its kind; a reply is checked; a hard link stays unsupported
- [`vfs_readdir.rs`](tests/vfs_readdir.rs#L2 "read_dir") (4 tests): `read_dir` asks for the link marks with the flag the server reads, a link reads as a symlink to its maker and as a file to another process, a mark counts only at the end of a child named whole, and a directory through `..` stays refused
- [`vfs_canonicalize.rs`](tests/vfs_canonicalize.rs#L2 "realpath") (7 tests): `canonicalize` replaces each link on the way, climbs `..` from a target, stops at the fortieth link, asks nothing at or above the file root, and answers a rooted caller with a stat
- [`vfs_canon_store.rs`](tests/vfs_canon_store.rs#L2 "link store as shipped") (1 test): `canonicalize` over the link store as shipped, as the tool at the run root: a link of its child leads it to no path of its pack, and its own link resolves
- [`vfs_remove_tree.rs`](tests/vfs_remove_tree.rs#L2 "remove_dir_all") (3 tests): `remove_dir_all` removes a link given or met, never its target
- [`vfs_times_nofollow.rs`](tests/vfs_times_nofollow.rs#L2 "set_times_nofollow") (2 tests): `set_times_nofollow` asks the file service not to follow, and a link there is a loop
- [`vfs_open_reply.rs`](tests/vfs_open_reply.rs#L2 "descriptor") (3 tests): an open installs a descriptor only after one whole VFS handle arrives
- [`vfs_read_reply.rs`](tests/vfs_read_reply.rs#L2 "standard") (3 tests): a read reply larger than the buffer or the transfer limit is refused before any copy
- [`vfs_write_reply.rs`](tests/vfs_write_reply.rs#L2 "standard") (3 tests): a write count that is missing, short, too large or followed by extra bytes is refused

## Run it

```sh
cargo test --manifest-path userland/std_pal_proofs/Cargo.toml
```

Run here on 2026-12-23 with `--offline` and a scratch `CARGO_TARGET_DIR`: 161 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

The CI job [`ci-every-arch-proofs`](../../.github/workflows/ci-every-arch-proofs.yml#L55 "working-directory: userland/std_pal_proofs") also runs this crate on aarch64 and riscv64 under qemu-user, so the trampolines and thread pointer reads execute on each architecture.

## Limits

- Threads here are Linux threads entered by `enter.rs`; the real kernel spawn path, scheduler and futex are not exercised.
- The file-service tests check reply parsing and refusal; they do not run `capsule_vfs` as a capsule or reach a disk.
- `attr.rs` and `dir.rs` of std use macros only std has, so `FileType::is_symlink` and the metadata of a directory entry are checked on a boot by [spawn_proof](../capsule_spawn_proof/README.md), not here.
- Only std and libc code that is mounted is covered; the rest of the platform layer is listed in the [nonos-std](../../toolchain/nonos-std/README.md) table, not proved here.
