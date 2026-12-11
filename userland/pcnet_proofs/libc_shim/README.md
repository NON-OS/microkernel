# pcnet_proofs_libc_shim

The things the included driver files take from `nonos_libc`, with the broker
calls recorded per thread. Each test runs on its own thread, so nothing here
needs a lock.

It is the `nonos_libc` that `pcnet_proofs` build against on the host, in
place of the real libc. It exists only for host tests and fuzzing: no
capsule and no image links it.

| Module | What it stands in for |
|---|---|
| `deadline.rs` | The uptime deadline the driver waits on, on the host clock |
| `debug.rs` | The console: every line the driver logs on this thread |
| `dma.rs` | `mk_dma_map` answering from a script: each call takes the next entry, a device address or a negative errno, and records the flags it was asked |
| `entropy.rs` | `crypto_random`, switchable per thread so a test can take entropy away |
| `grants.rs` | The broker release calls, recorded in order per thread |
| `pci.rs` | The PCI command write, recorded per thread, with a scripted answer |
| `safe_forms.rs` | libc safe forms of the calls this stand-in fakes, each on the raw call of the stand-in, under the names and paths libc gives them |

It has no tests of its own; the crates that use it test through it. A call a
mounted file makes that the shim does not provide is a build error in those
crates, never a silent default.
