# net_proofs_shim

The calls a network capsule makes into nonos_userland_libc, answered on the
host.

The IPC calls of a capsule go to whatever responder the proof installed, which
plays the service on the other end. Its replies to its own callers are kept,
in order, for the proof to read. Time stands still unless the proof moves it
or the capsule yields, and a yield moves it one millisecond, so a loop that
waits on the clock always ends.

The state here is process wide, as the statics of the capsule are, so a proof
holds `serial()` for its whole run.

It is the `nonos_libc` that `net_proofs`, `net_core_proofs`,
`net_anon_proofs`, `dhcp_proofs`, `dns_proofs`, `udp_proofs`,
`sockets_proofs` and the sockets fuzz targets build against on the host, in
place of the real libc. It exists only for host tests and fuzzing: no
capsule and no image links it.

| Module | What it stands in for |
|---|---|
| `ipc.rs` | IPC: calls out to the service the proof plays, and replies kept for it |
| `process.rs` | The process calls: the allocator of the host is already up, an exit is a proof failure, and a process ends only when the proof ends it |
| `push.rs` | What a capsule does beyond calls and replies: sends straight into the inbox of a pid (MkIpcSendToPid), looks a service up by name, and asks the kernel which process a thread belongs to (MkThreadGroup) |
| `random.rs` | Entropy for the proofs: a fixed xorshift stream, so every run draws the same keys and transaction ids |
| `serial.rs` | One proof at a time |
| `slices.rs` | The slice-taking calls nonos_userland_libc wraps its raw ones in (libc/src/ipc/slice.rs, slice_recv.rs, slice/bytes.rs, slice/service.rs), answered by the raw ones of this shim, so a capsule that moved to them runs here unchanged |
| `time.rs` | A clock the proof owns, and the deadline of libc on it |
| `timeout.rs` | A bounded call, and the timeout the last one of the capsule asked for, so a proof can see what bound a call was given |

It has no tests of its own; the crates that use it test through it. A call a
mounted file makes that the shim does not provide is a build error in those
crates, never a silent default.
