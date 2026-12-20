# capsule_net_nym: authority, trust and privacy

This page covers what the capsule is allowed to do, what it trusts, and what it keeps.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0003c` (`Capsule.mk`): Network, IPC, Memory and Crypto.
`CAPSULE_OPTIONAL_CAPS = 0x100` is Debug, which only a `capsule-serial-debug` build grants.
No FileSystem, Hardware, driver, MMIO, IRQ, DMA, PIO, Admin or graphics bit. The kernel
mirror `spawn.rs` requests `IPC | Memory | Crypto | Network` and `serial_debug_cap()`.

### Trust

A session is refused over a topology that has not been admitted
(`userland/capsule_net_nym/src/state/table/topology_gate.rs:20`). A directory records where it came
from (`userland/capsule_net_nym/src/topology/directory.rs:25`), and `userland/capsule_net_nym/src/topology/admissible.rs` decides:

- `Signed`: fetched over the network, checked against an authority the operator installed.
- `Image`: compiled into the kernel, already measured, dual signed with Ed25519 and ML-DSA-65,
 and enrolled for the STARK spawn gate (its booted run is in progress).
- `Fetched`: node list fetched over TLS from nym-api, the certificate chain checked against
 `validator.nymtech.net`. It is admitted without an operator signature and is valid for one
 hour (`userland/capsule_net_nym/src/topology/fetched.rs`).

There is no route-signing key. Minting one would create a single seed whose
theft redirects every route the system takes, and the image already carries a
stronger guarantee than that key could add. Each mix hop is authenticated
again by its packet key when a header is sealed for it, so a stale entry
costs a dropped packet rather than a redirected one.

## Privacy and persistence

- Nothing is written to storage. The client Ed25519 identity is generated on first use and
 never persisted, so a gateway cannot link two boots of the same machine; bandwidth credit
 tied to an identity does not survive a reboot (`userland/capsule_net_nym/src/state/identity.rs`).
- The directory fetch is not anonymous: it goes to `validator.nymtech.net` at a pinned address
 (`userland/capsule_net_nym/src/directory_sync/live.rs`) over TLS, before any mixnet exists. No DNS query is made.
- Cover traffic is sent when a caller asks with `OP_COVER_TICK` and the timing policy says it
 is due (`userland/capsule_net_nym/src/server/handlers/cover.rs`); the capsule does not emit cover on its own timer.
- The serial log names the gateway address and each failed stage, not destinations or payload.
