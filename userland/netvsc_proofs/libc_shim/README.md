# netvsc_proofs_libc_shim

The things the included driver and serve files take from `nonos_libc`, each
recorded per thread; every test runs on its own thread.

It is the `nonos_libc` that `netvsc_proofs` build against on the host, in
place of the real libc. It exists only for host tests and fuzzing: no
capsule and no image links it.

| Module | What it stands in for |
|---|---|
| `devices.rs` | The device list, as a test sets it |
| `ipc.rs` | The reply path, the StoreWrite answer, the console and the clock |
| `safe_forms.rs` | libc safe forms of the calls this stand-in fakes, each on the raw call of the stand-in, under the names and paths libc gives them |

It has no tests of its own; the crates that use it test through it. A call a
mounted file makes that the shim does not provide is a build error in those
crates, never a silent default.
