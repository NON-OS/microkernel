# nonos_vault

Sealing a record to this machine, so it can be written anywhere. A sealed
record is ChaCha20-Poly1305 (`nonos_seal`) over the bytes of the caller, under a
key derived from the machine root the TPM produces from its owner seed and the
boot PCRs. The blob can sit on a disk somebody takes; it opens only on this
machine in this boot state. The keyring seals the account key of the wallet
under the record name `keyring.wallet.account`; the payment capsule, the
shield and `nonos_memory` use it too.
The vault path is described in
[docs/using/wallet.md](../../docs/using/wallet.md) and the
machine key in [docs/security/measured-boot-and-tpm.md](../../docs/security/measured-boot-and-tpm.md).

It is a `no_std` library with no capsule, service or capability word.

## How a record is sealed

- The caller derives the machine root under `ROOT_LABEL`,
  `\x01nonos.vault.root.v2`, a label the kernel binds to the caller, so two
  capsules never share a root (`src/subkey.rs`). The retired unbound label
  `nonos.vault.root.v1` is kept as `LEGACY_ROOT_LABEL` only to open and reseal
  old records.
- `subkey` runs HKDF-SHA256 with the fixed salt `SALT` (the v1 bytes, so old
  records still derive the same key) and
  `nonos.vault.record.v1:` plus the record name (1 to 64 bytes) as the info,
  so each record has its own key.
- `seal` refuses an all-zero nonce, writes a 12-byte header (`NONOSVLT`,
  version 2, the length of the record name, a reserved byte), the nonce, the
  ciphertext and the tag. The header is also the associated data.
- `open` checks length, magic, version and the length of the record name before any
  key is derived, and authenticates the header bytes of the record.

## What it does not do

- It does not survive a firmware, bootloader or kernel change: a moved PCR
  changes the root and every record stops opening.
- It does not stop rollback. An older blob opens as well as a newer one. That
  would need a TPM NV counter per record; the only NV counter in use is the
  boot floor the bootloader advances.
- It is not for anything meant to be unlinkable between boots.

## Tests

16 host tests under `src/tests/`: known keys, records, fixtures and refusals.

```sh
cd userland/nonos_vault
cargo test --release
```

No CI job names this crate directly.
