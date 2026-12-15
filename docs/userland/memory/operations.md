# Memory and the Vault: operations

`nonos_memory` and `nonos_vault` are `no_std` Rust libraries that build and test on the host with `cargo`; they do no input or output and draw no randomness, so a caller hands in every key, nonce and machine root. This page lists how to test them, the calls a developer makes, the bytes they write, and what they do not do yet. The design is in [design.md](design.md); the status rows are in the [README](README.md#status-in-094).

## Build and test

Each crate is its own Cargo workspace with `test-lane = true` in its manifest ([`nonos_memory/Cargo.toml:15`](../../../userland/nonos_memory/Cargo.toml#L15 "test-lane"), [`nonos_vault/Cargo.toml:15`](../../../userland/nonos_vault/Cargo.toml#L15 "test-lane")). Counts below are from `cargo test --release` run at commit 2ffdec5da1 on 2026-12-14.

| Command | Tests | What they hold |
|---|---|---|
| `cargo test --release --manifest-path userland/nonos_memory/Cargo.toml` | 48 passed | records, refusals, forgetting, the sealed table and its refusals, the TPM floor, the store, recall, the image, amnesic tables ([`src/tests/`](../../../userland/nonos_memory/src/tests/mod.rs)) |
| `cargo test --release --manifest-path userland/nonos_vault/Cargo.toml` | 16 passed | per-record keys, fixtures, legacy records, refusals ([`src/tests/`](../../../userland/nonos_vault/src/tests/mod.rs)) |
| `cargo test --release --manifest-path userland/kernel_proofs/Cargo.toml thought_grant` | 4 passed | the kernel grant filter: narrowing, refusals, recall keeps exactly the granted records ([`tests.rs:77`](../../../userland/kernel_proofs/src/thought_grant/tests.rs#L77 "recall_keeps_exactly_the_granted_records")) |
| `cargo test --release --manifest-path userland/tpm_key_proofs/Cargo.toml vault_root` | 6 passed | `ROOT_LABEL` is bound and differs per capsule; the legacy label only for the keyring and the shield ([`vault_root_tests.rs:43`](../../../userland/tpm_key_proofs/src/security/tpm/machine_key/vault_root_tests.rs#L43 "bound_label")) |

The Lean model of the filter is `formal/Formal/Thought/Grant.lean` and `Recall.lean` (row F-15 of [formal.md](../../release/0.9.4/formal.md), partial); `lake build` in `formal/` checks every theorem ([formal/README.md](../../../formal/README.md)).

## The Memory API

Exported from the crate root ([`lib.rs:54-60`](../../../userland/nonos_memory/src/lib.rs#L54-L60 "MemoryError")).

| Call | Does | Code |
|---|---|---|
| `Store::new()`, `Store::amnesic()` | an empty store; an amnesic one whose table is never sealed | [`store.rs:41`](../../../userland/nonos_memory/src/store.rs#L41 "new"), [`store.rs:46`](../../../userland/nonos_memory/src/store.rs#L46 "amnesic") |
| `remember(label, text, key, nonce)` | seals and keeps a text; returns its `RecordId` | [`store.rs:53`](../../../userland/nonos_memory/src/store.rs#L53 "remember") |
| `read(label, record)` | the text, opened under its key | [`store.rs:78`](../../../userland/nonos_memory/src/store.rs#L78 "read") |
| `recall(granted, query, k)` | at most `k` `Hit { label, record, score }` from the granted labels | [`recall.rs:41`](../../../userland/nonos_memory/src/recall.rs#L41 "recall") |
| `forget(label, record)`, `forget_label(label)` | erases a key, its bytes and its words; a label whole | [`store.rs:88`](../../../userland/nonos_memory/src/store.rs#L88 "forget"), [`store.rs:100`](../../../userland/nonos_memory/src/store.rs#L100 "forget_label") |
| `image()`, `Store::load(keys, image)` | the sealed records for a disk; the store again under a key table | [`image.rs:51`](../../../userland/nonos_memory/src/image.rs#L51 "image"), [`image.rs:71`](../../../userland/nonos_memory/src/image.rs#L71 "load") |
| `keys()` | the `KeyTable`, to seal | [`store.rs:106`](../../../userland/nonos_memory/src/store.rs#L106 "keys") |
| `seal_table(keys, generation, root, nonce)` | the table as Vault record `memory.keys` | [`sealed.rs:57`](../../../userland/nonos_memory/src/sealed.rs#L57 "seal_table") |
| `open_table(root, blob, floor)` | `Opened { keys, generation }`, or `Stale` below the floor | [`sealed.rs:77`](../../../userland/nonos_memory/src/sealed.rs#L77 "open_table") |
| `seal`, `open`, `KeyTable` | one record against a table, without a store | [`record.rs:67`](../../../userland/nonos_memory/src/record.rs#L67 "seal"), [`record.rs:90`](../../../userland/nonos_memory/src/record.rs#L90 "open"), [`keys.rs:37`](../../../userland/nonos_memory/src/keys.rs#L37 "KeyTable") |

Errors are `MemoryError`: `NoEntropy`, `Duplicate`, `NoKey`, `BadLength`, `BadHeader`, `AuthFailed`, `BadTable`, `Stale { generation, floor }`, `Amnesic`, `BadImage`, `Exhausted` and `Vault(VaultError)` ([`error.rs:22`](../../../userland/nonos_memory/src/error.rs#L22 "MemoryError")).

No IPC operation, system call or capsule serves Memory: no crate outside it depends on `nonos_memory` ([`Cargo.toml:8`](../../../userland/nonos_memory/Cargo.toml#L8 "nonos_memory")). The roadmap names a `memory_recall(thought, query, k)` system call; it does not exist yet ([memory.md](../../roadmap/memory.md)).

## The Vault API

| Call | Does | Code |
|---|---|---|
| `seal(root, record, plaintext, entropy, out)` | seals under the key for `record`; `out` holds `plaintext.len() + OVERHEAD` | [`seal.rs:34`](../../../userland/nonos_vault/src/seal.rs#L34 "seal") |
| `open(root, record, sealed, out)` | the plaintext length; nothing written to `out` unless the tag verifies | [`open.rs:32`](../../../userland/nonos_vault/src/open.rs#L32 "open") |
| `subkey(root, record)` | the per-record key, HKDF-SHA256 | [`derive.rs:23`](../../../userland/nonos_vault/src/derive.rs#L23 "subkey") |
| `ROOT_LABEL`, `LEGACY_ROOT_LABEL` | the label to fetch the root under; the retired one, to open old records | [`subkey.rs:47`](../../../userland/nonos_vault/src/subkey.rs#L47 "ROOT_LABEL"), [`subkey.rs:37`](../../../userland/nonos_vault/src/subkey.rs#L37 "LEGACY_ROOT_LABEL") |
| `HEADER_LEN`, `OVERHEAD`, `MAX_RECORD` | 12, header plus 12-byte nonce plus 16-byte tag, 64 | [`blob.rs:31-34`](../../../userland/nonos_vault/src/blob.rs#L31-L34 "HEADER_LEN"), [`subkey.rs:70`](../../../userland/nonos_vault/src/subkey.rs#L70 "MAX_RECORD") |

Errors are `VaultError`: `NotAVault`, `NoKey`, `Tampered` (another machine and altered bytes are not told apart), `BadLength`, `NoEntropy` ([`error.rs:22`](../../../userland/nonos_vault/src/error.rs#L22 "VaultError")). A capsule fetches the root with `machine_key(ROOT_LABEL)` and passes it in; the keyring does so for one seal or open at a time ([`capsule_keyring/src/vault/root.rs:30`](../../../userland/capsule_keyring/src/vault/root.rs#L30 "machine_root")).

The keyring is the IPC face of the Vault: `OP_VAULT_SEAL` (23) and `OP_VAULT_OPEN` (24) seal and reopen the wallet account key as record `keyring.wallet.account`, and only the wallet endpoints may call them ([`types.rs:40-41`](../../../userland/capsule_keyring/src/protocol/types.rs#L40-L41 "OP_VAULT_SEAL"), [`record.rs:28`](../../../userland/capsule_keyring/src/vault/record.rs#L28 "keyring.wallet.account"), [`rule.rs:30`](../../../userland/capsule_keyring/src/server/vault_gate/rule.rs#L30 "VAULT_HOLDERS")). The payment capsule and the shield call the library directly ([`capsule_payment/src/keys/record.rs:45`](../../../userland/capsule_payment/src/keys/record.rs#L45 "seal"), [`guard_wrap.rs:20`](../../../userland/capsule_shield/src/guard_wrap.rs#L20 "LEGACY_ROOT_LABEL")).

## Formats

| Bytes on disk | Layout | Code |
|---|---|---|
| Memory record | `NONOSMEM`, version 1, 3 reserved, label, record id (28-byte header, the associated data), 12 nonce, ciphertext, 16 tag | [`record.rs:27-31`](../../../userland/nonos_memory/src/record.rs#L27-L31 "MAGIC") |
| Key table plaintext | `NONOSMKT`, version 2, 3 reserved, count (4), generation (8), then 48 bytes per record: label, id, key | [`encode.rs:29-32`](../../../userland/nonos_memory/src/encode.rs#L29-L32 "MAGIC") |
| Store image | `NONOSMST`, version 1, 3 reserved, next id (8), count (4), then length (4) and bytes per sealed record | [`image.rs:44-46`](../../../userland/nonos_memory/src/image.rs#L44-L46 "MAGIC") |
| Vault record | `NONOSVLT`, version 2 (2 bytes), name length, reserved, 12 nonce, ciphertext, 16 tag | [`blob.rs:23-31`](../../../userland/nonos_vault/src/blob.rs#L23-L31 "MAGIC") |

## Limits

- Nothing captures records: no vault, shell, browser or agent writes to the store (M-1 built), and nothing writes the image and sealed table to a disk ([ai.md](../../release/0.9.4/ai.md)).
- Recall trusts the `granted` list it is given; the kernel filter has no caller and there is no recall system call (M-2 open, M-3 partial). Injection through recalled text is untested (M-6 open).
- No capsule reads or advances the TPM counter that `open_table` needs as its floor (M-4 built); no login marks a session amnesic (M-5 built).
- Recall is a word count, not a model ranking; no embedding index exists ([`part.rs:61`](../../../userland/nonos_memory/src/part.rs#L61 "scores")).
- A Vault record stops opening after a firmware, bootloader or kernel change, and the Vault alone does not stop rollback; the only NV counter in use is the boot floor ([`nonos_vault/src/lib.rs:37-48`](../../../userland/nonos_vault/src/lib.rs#L37-L48 "rollback")).
- Gates M1 to M6 and V1 to V6 are open ([0.9.4-gates-city.md](../../release/0.9.4-gates-city.md)); backups to a paired machine are the Mesh, [mesh.md](../tide/mesh.md), gate MS5 open.

## Check it yourself

```sh
cargo test --release --manifest-path userland/nonos_memory/Cargo.toml
cargo test --release --manifest-path userland/nonos_vault/Cargo.toml
cargo test --release --manifest-path userland/kernel_proofs/Cargo.toml thought_grant
cargo test --release --manifest-path userland/tpm_key_proofs/Cargo.toml vault_root
grep -rn "nonos_memory" --include=Cargo.toml userland
```
