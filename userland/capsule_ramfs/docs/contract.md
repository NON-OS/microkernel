# capsule_ramfs: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

The capsule is a normal IPC service:

- `MkIpcRecv` receives requests on `service:4096:ramfs`.
- `MkIpcSend` replies on the reply path of the caller.
- `CryptoRandom` draws each file key and nonce; `CryptoEncrypt` and
  `CryptoDecrypt` seal and open its bytes with ChaCha20-Poly1305.
- `MkPidAlive` finds handles of callers that ended.
- `MkExit` is used for fatal startup failure.
- The kernel-side mirror is `src/fs/ramfs_capsule`, which embeds the signed
  ELF in the kernel and spawns it with IPC, Memory and Crypto.

The kernel routes IPC and schedules the process. It does not keep file tables,
file bytes, directory policy, or ramfs mutation logic.

## Interface contract

| Surface | Purpose |
|---|---|
| file protocol | five ops, `OP_OPEN` (flags `OPEN_FLAG_CREATE`, `OPEN_FLAG_TRUNCATE`), `OP_CLOSE`, `OP_READ`, `OP_WRITE`, `OP_TRUNCATE` |
| handle table | runtime mapping of caller handles to in-memory records |
| IPC reply | returns bytes or deterministic errno values |

## Authority

The manifest grants `IPC`, `Memory` and `Crypto`
(`CAPSULE_REQUIRED_CAPS = 0x38`). Crypto is for the random keys and nonces and
the AEAD calls. It has no driver, MMIO, IRQ, DMA, PIO, network, admin, debug,
or persistent-storage authority.

## Privacy and persistence

All file bytes are memory-resident, sealed per file with a fresh random
key; every write opens the whole file, patches it, and seals it again under a
fresh nonce. They vanish when the capsule exits or the
system reboots. The capsule does not write to disk. Clients must treat the
service as volatile scratch state, not durable storage.
