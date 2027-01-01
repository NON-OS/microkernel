# usbnet_proofs_libc_shim

The calls the USB network core makes into nonos_libc, answered on the host.
Standing in, not stubbing out: an IPC call reaches whatever plays
driver.xhci0 in the proof, entropy comes from a generator a proof can switch
off, each log line is kept, and the uptime clock moves only when the proof
advances it, so a test says what a slow device costs.

Every piece of state here is per thread, as each test runs on its own;
`serial` keeps proofs that reach the statics apart of the core.

It is the `nonos_libc` that `usbnet_proofs` and its fuzz targets build
against on the host, in place of the real libc. It exists only for host
tests and fuzzing: no capsule and no image links it.

| Module | What it stands in for |
|---|---|
| `debug.rs` | The serial log: every line the core writes, kept for the proof |
| `entropy.rs` | CryptoRandom, with a switch |
| `inbox.rs` | the inbox of the core, where the requests of the net.core arrive; empty unless a proof plays the callers |
| `ipc.rs` | IPC: driver.xhci0 played by the proof |
| `safe_forms.rs` | libc safe forms of the calls this stand-in fakes, each on the raw call of the stand-in, under the names and paths libc gives them |
| `serial.rs` | One proof at a time where the core keeps state of its own: the bind budget in its xHCI client is process wide, as it is in the capsule, while the clock here is per thread, so two searches run side by side would each see the budget of the other |
| `time.rs` | The uptime clock, in milliseconds |

It has no tests of its own; the crates that use it test through it. A call a
mounted file makes that the shim does not provide is a build error in those
crates, never a silent default.
