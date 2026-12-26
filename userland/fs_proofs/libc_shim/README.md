# fs_proofs_libc_shim

The `nonos_libc` that the vfs block layer and ramfs link on the host, for
[`fs_proofs`](../README.md), its [`ramfs_host`](../ramfs_host/README.md)
crate, and the tests of `nonos_disk` ([`../../nonos_disk/Cargo.toml`](../../nonos_disk/Cargo.toml)).
It answers the store calls as the kernel `MkStoreRead` and `MkStoreWrite` do,
over an in-memory disk per test thread that a test can remove, make fault, or
cut power to after a given sector ([`src/lib.rs:17`](src/lib.rs#L17 "nonos_libc")).
No capsule and no image links it.

| Module | What it stands in for |
|---|---|
| [`userland/fs_proofs/libc_shim/src/store.rs:41`](src/store.rs#L41 "STORE_BASE_LBA") | `MkStoreRead` and `MkStoreWrite`: shape, window, then disk, with the kernel errno |
| [`disk.rs`](src/disk.rs#L24 "SECTOR") | the disk itself; unwritten sectors read as zeros |
| [`userland/fs_proofs/libc_shim/src/store.rs:46`](src/store.rs#L46 "EPERM") | `MkDriveRead` over one package drive image per thread |
| [`crypto.rs`](src/crypto.rs#L25 "TAG") | the three ramfs crypto calls, with kernel sizes and refusals and no real cipher |
| [`keeping.rs`](src/keeping.rs#L24 "KEEPING") | `MkKeeping`, amnesic until a test says otherwise |
| [`clock.rs`](src/clock.rs#L24 "NOW") | a clock that moves 1 ms per reading, so budgeted loads resume |
| [`debug.rs`](src/debug.rs#L23 "LINES"), [`thread.rs`](src/thread.rs#L20 "THREAD_GROUP") | the per-thread kernel log, and `MkThreadGroup` |

The cipher is a stand-in, so these tests say nothing about the strength of
the seal. The shim has no tests of its own.
