# capsule_crypto: wire, state, rules and release

This page gives the wire format, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

Every message starts with the `NOCX` magic (`0x4E4F4358`) and protocol version
1, in a 20-byte header: `u32` magic, `u16` version, `u16` op, `u16` flags,
`u16` reserved, `u32` request id, `u32` payload length, then the payload. The
reply uses the same header and carries an `i32` status ahead of the result
bytes. The kernel side of the layout is a mirror in
`src/security/crypto_capsule/protocol.rs`, which reports drift as
`ProtocolMismatch`.

## State ownership

Stateless across requests. The capsule owns transient per-operation buffers
only and wipes them. `capsule_keyring` owns long-lived key material.

## Operating rules

- Compute every primitive in process; make no crypto syscall and hold no Crypto
  capability.
- Reject an all-zero AEAD nonce and any input past its per-op bound before
  touching the backend.
- Wipe operation buffers after use; never persist a plaintext, digest or key.

## Release target

0.9.2.

## Release evidence

The static gate `nonos-ci/run-static-checks.sh` runs
`scripts/check_mirror_caps.py` over the capability word of the spawn mirror and
enforces that `handle_crypto_encrypt`/`decrypt` and the hash shims route
through the client of this capsule rather than kernel-resident AEAD or hash code.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x18`.
- [ ] Protocol header matches the kernel mirror (no `ProtocolMismatch`).
- [ ] The static gate passes, including the mirror capability check.
