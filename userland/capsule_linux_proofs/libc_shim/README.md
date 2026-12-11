# capsule_linux_proofs_libc_shim

The kernel calls the mounted capsule_linux files make, over state a test or
fuzz target sets: a guest memory to read (peer.rs) and the replies parked
threads are answered with (foreign.rs). Per thread, so tests running side by
side never see those of each other.

It is the `nonos_libc` that `capsule_linux_proofs` and its fuzz targets
build against on the host, in place of the real libc. It exists only for
host tests and fuzzing: no capsule and no image links it.

| Module | What it stands in for |
|---|---|
| `foreign.rs` | MkForeignReply: the answer a parked guest thread is woken with, kept in order for the caller to read back |
| `peer.rs` | MkPeerCopy read: the memory of one guest, one span of it mapped |

It has no tests of its own; the crates that use it test through it. A call a
mounted file makes that the shim does not provide is a build error in those
crates, never a silent default.
