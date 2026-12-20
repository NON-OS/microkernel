# capsule_entropy: runtime and release

How the service starts and runs, how it fails, what it implements, its wire and state, its operating rules and its release gates.

## Runtime lifecycle

Spawned once at init through the verified path, before the crypto capsule. It
registers `service:4100:entropy_pool`, then loops: `MkIpcRecv` for a request,
dispatch, `MkIpcSend` for the reply. On a fatal startup failure it calls
`MkExit`; the supervisor restarts it.

## Failure model

Bad request sizes and source failure return protocol errors
([`src/protocol/errno.rs`](../src/protocol/errno.rs)). On x86_64 `source::fill` reads `RDRAND`, retrying up
to 32 times per word, and reports `EIO` rather than substituting a weaker
source. The service never fabricates entropy to satisfy a caller. On aarch64 a
first seed requested through `crypto_random` leads back into the lock the
the caller of kernel holds, so that path is driven by the kernel, not a direct
userland reseed.

## Current implemented surface

The four operations above, served by the handlers under `src/server/handlers/`,
over the per-arch source in `src/pool/source/`. Nothing else: no second code
path, no persistent state.

## Wire format

Every message starts with the `NOEN` magic (`0x4E4F454E`) and protocol version
1, in a 20-byte header: `u32` magic, `u16` version, `u16` op, `u16` flags,
`u16` reserved, `u32` request id, `u32` payload length, then the payload. Get
the payload of random is a little-endian `u32` length. The reply uses the same header
and carries an `i32` status in the first 4 bytes of its payload, then the result
bytes.

## State ownership

Stateless except for the four counters reported by get stats (requests, bytes
served, reseed calls, source failures). No heap state survives a request; no
files, no sessions.

## Operating rules

- Read the hardware source on every request; keep no mixed pool.
- Report `EIO` on source failure, never a weaker or fabricated source.
- `reseed` checks and counts only; it stores nothing.
- The x86_64 source is `RDRAND` only; the aarch64 source is `crypto_random`,
  which the kernel serves from the generator this capsule seeds.

## Release target

0.9.2.

## Release evidence

The static gate `nonos-ci/run-static-checks.sh` enforces that
`handle_crypto_random` routes through the client of this capsule rather than a kernel
`fill_random` shim, and runs `scripts/check_mirror_caps.py` over the spawn
the capability word of the mirror.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x38`.
- [ ] Protocol header matches the kernel mirror.
- [ ] The static gate passes, including the mirror capability check and the
      `CryptoRandom` routing guard.
