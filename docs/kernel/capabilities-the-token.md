# Capabilities: The token

Part of [Capabilities](capabilities.md).

## The token

Each process holds one `CapabilityToken`: the owning module id, the list of
capabilities, an optional expiry, a nonce, a 64 byte signature, and the
authority fields token id, subject pid, subject ASID, measurement, boot session
nonce, revocation epoch and delegation depth
(`src/capabilities/token/types/defs.rs:22-39`).

`new_token` mints a process token with no expiry, bound to the pid, its address
space id, the boot session nonce and the current revocation epoch of the process, and
signs it ([`src/process/caps/locked.rs:54-75`](../../src/process/caps/locked.rs#L54-L75 "new_token")). The mint fails closed: `new_token`
returns `None` until the boot session nonce exists, so no token is bound to a
zero nonce ([`src/process/caps/locked.rs:45-52`](../../src/process/caps/locked.rs#L45-L52 "binding")).

The `signature` field of the token is a message authentication code, not a public key
signature: `mac64` over the 128 byte `token_material`, one keyed BLAKE3 hash of the
material read to 64 bytes of extended output
(`src/capabilities/token/material.rs:45-54`). Only the kernel holds the key, so
only the kernel can make or check one. `init_token_signing_key` draws the 32 key
bytes at boot with `get_bytes_secure` and halts if the draw reports a failure
([`src/kernel_core/init/platform/token_signing_key.rs:24-35`](../../src/kernel_core/init/platform/token_signing_key.rs#L24-L35 "get_bytes_secure")). The draw never
does: `get_bytes_secure` always returns success
([`src/crypto/random_api/basic.rs:46-50`](../../src/crypto/random_api/basic.rs#L46-L50 "get_bytes_secure")), so on a machine with no hardware
random source the key comes from the cycle counter, as [Randomness and
cryptography](../security/randomness-and-cryptography.md#when-a-source-is-missing)
explains. `set_signing_key` refuses a second key
([`src/capabilities/token/signing_key.rs:21-33`](../../src/capabilities/token/signing_key.rs#L21-L33 "set_signing_key")).

The `[token]` and `[mac]` tables of `abi/caps.toml` describe a different design,
a SHA3-256 MAC under the context `NONOS_CAP_V1` ([`abi/caps.toml:85-93`](../../abi/caps.toml#L85-L93 "NONOS_CAP_V1")). Nothing
under `src/` uses that context; the kernel token is the keyed BLAKE3 one above.
