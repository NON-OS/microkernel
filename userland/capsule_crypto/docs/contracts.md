# capsule_crypto: the contracts

This page gives the microkernel contract of the capsule, the interface it offers, and the authority it holds.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x18`: IPC (`0x8`) and Memory (`0x10`), and nothing
  else. The kernel mirror (`src/security/crypto_capsule`) requests the same two
  bits. There is no optional mask.
- Service `service:4102:crypto_pool`, reply `reply:4103:endpoint.4294967300`.
- The feature `nonos-capsule-crypto` is in `microkernel-crypto`,
  `microkernel-terminal-only`, `microkernel-desktop-offline` (and the desktop
  sets built on it) and the smoke sets. Init spawns it in `spawn_after_ramfs`
  after the entropy capsule (`src/userspace/init/spawn_plan/core.rs`).
- Not every crypto syscall reaches here. The kernel serves `CryptoRandom` from
  its own generator, `CryptoKeccak256` with its own SHA-3 code and
  `CryptoMachineKey` from the TPM, and keeps the cryptography it needs for
  itself, such as capsule signature checks.

## Interface contract

The capsule runs one receive loop (`userland/capsule_crypto/src/server/runner.rs`) and serves these
operations through `userland/capsule_crypto/src/server/dispatch.rs`:

| Surface | Operations (op id) |
|---|---|
| hash | BLAKE3 (`1`), SHA3-256 (`2`), SHA-256 (`4`), SHA-512 (`5`), SHA-384 (`20`) |
| verify | Ed25519 (`6`), P-256 ECDSA (`18`), P-384 ECDSA (`19`), RSA (`21`) |
| AEAD | ChaCha20-Poly1305 seal/open (`10`/`11`), AES-256-GCM seal/open (`12`/`13`) |
| key agreement | X25519 public key (`14`), shared secret (`15`) |
| MAC and KDF | HMAC-SHA256 (`16`), HKDF-SHA256 (`17`) |
| health | healthcheck (`3`) |

An unknown op id is answered with `EINVAL`. Inputs are bounded: hashes to
`MAX_INPUT_BYTES` (65536), verify messages to `MAX_VERIFY_MESSAGE_BYTES` (1 MiB),
AEAD plaintext to `MAX_AEAD_PT_BYTES` (1 MiB) and AAD to 256 bytes. Sealing
refuses an all-zero nonce. SHA-384 and the P-256, P-384 and RSA verifiers have
no syscall in front of them; callers reach them over IPC only.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18` is the whole authority the capsule asks for: IPC
for `mk_ipc_recv`/`mk_ipc_send`, and Memory for the heap. `CAP_CRYPTO` is the
caller-facing gate the kernel client checks; the capsule itself does not hold
it, and it draws no randomness from the kernel, so it holds no Crypto. It holds
no driver, MMIO, IRQ, DMA, PIO, filesystem, network, admin or debug capability.
The kernel installs the mask from the verified manifest at spawn; the capsule
cannot widen it.
