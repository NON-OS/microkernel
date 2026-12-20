# capsule_entropy: contracts and authority

What the entropy service needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x18`: IPC (`0x8`) and Memory (`0x10`). The kernel
  mirror (`src/security/entropy_capsule`) requests the same two bits. There is no optional mask.
- Service `service:4100:entropy_pool`, reply `reply:4101:endpoint.4294967299`.
- The feature `nonos-capsule-entropy` is in `microkernel-entropy`,
  `microkernel-terminal-only`, `microkernel-desktop-offline` (and the desktop
  sets built on it) and the smoke sets. Init spawns it in `spawn_after_ramfs`
  before the crypto capsule (`src/userspace/init/spawn_plan/core.rs`).
- The kernel does not route each `CryptoRandom` call here. It serves those from
  its own ChaCha20 generator, keyed from this capsule, and falls back to raw
  hardware reads only when the generator was never seeded.

## Interface contract

One receive loop ([`src/server/runner.rs`](../src/server/runner.rs)) serves four operations through
[`src/server/dispatch.rs`](../src/server/dispatch.rs):

| Operation (op id) | Behaviour |
|---|---|
| get random (`1`) | returns up to `MAX_RANDOM_BYTES` (4096) from the source, `EMSGSIZE` above that, `EIO` when the source fails |
| get stats (`2`) | 32 bytes: requests, bytes served, reseed calls, source failures |
| reseed (`3`) | checks the length, at most `MAX_RESEED_BYTES` (256), and counts the call; it mixes nothing in |
| healthcheck (`4`) | answers that the service is up |

The kernel client asks for no capability on get random. It requires `Entropy`
of the caller for get stats and healthcheck, and `Admin` for reseed.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18` is the whole authority the capsule asks for: IPC
for `mk_ipc_recv`/`mk_ipc_send` and Memory for the heap. The aarch64 build
`crypto_random` call needs no capability. The capsule is the entropy authority, so it does
not hold `Capability::Entropy`; callers carry that bit and reach the pool over
IPC. It holds no driver, MMIO, IRQ, DMA, PIO, filesystem, network, admin or
debug capability. The kernel installs the mask from the verified manifest at
spawn; the capsule cannot widen it.

## Privacy and persistence

The capsule keeps only counters. It persists no samples and writes nothing to
disk. Request payloads and response bytes are transient IPC data. There is no
pool in the mixing sense: each get-random request reads the source afresh
([`src/pool/fill.rs`](../src/pool/fill.rs)).
