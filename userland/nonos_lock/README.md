# nonos_lock

`nonos_lock` is the lock screen passphrase as the keyring keeps it: never the passphrase, only an Argon2id tag of it under a random salt, with the count of wrong entries since the last right one ([`lib.rs:17`](src/lib.rs#L17 "passphrase")). It also holds the record and blob formats, the wrong-entry backoff, the rules a new passphrase meets, and the keyring wire the shell and setup speak. Its users are `capsule_keyring`, `capsule_desktop_shell` and `capsule_setup_wizard`, with `lock_proofs` and six more proof crates on the host (their `Cargo.toml`). `no_std`; the Argon2 is the kernel source, mounted by path ([`lib.rs:28`](src/lib.rs#L28 "argon2")).

## How it works

- The record is 62 bytes: `NLK1`, memory in KiB, passes, lanes, 16 byte salt, 32 byte tag, failures ([`record.rs:17`](src/record.rs#L17 "verifier")). Default [`PARAMS`](src/record.rs#L34 "PARAMS") are 64 MiB, 3 passes, 4 lanes.
- The tag is compared in constant time and every derived copy is wiped ([`verify.rs:17`](src/verify.rs#L17 "verifier"), [`userland/nonos_lock/src/wipe.rs:40`](src/wipe.rs#L40 "ct_eq")).
- [`FREE_TRIES`](src/backoff.rs#L22 "FREE_TRIES") 3 wrong entries cost nothing; each one after doubles the wait from 2000 ms to at most 15 minutes, and the count lives in the record, so a restart does not clear it ([`backoff.rs:17`](src/backoff.rs#L17 "FREE_TRIES")).
- A new passphrase is at least [`MIN_CHARS`](src/rules.rs#L20 "MIN_CHARS") 8 characters, at most 256 bytes, not all spaces, typed the same twice ([`chosen`](src/rules.rs#L48 "chosen")).
- On disk the record is sealed under the machine key, or plain on a machine with no TPM ([`blob.rs:17`](src/blob.rs#L17 "Sealed")).

| Op | Purpose |
|---|---|
| 32 [`OP_LOCK_SET`](src/wire.rs#L35 "OP_LOCK_SET") | set or change the passphrase |
| 33 [`OP_LOCK_CHECK`](src/wire.rs#L36 "OP_LOCK_CHECK") | check an entry |
| 34 [`OP_LOCK_LOAD`](src/wire.rs#L37 "OP_LOCK_LOAD") | hand the kept blob to the keyring |
| 35 [`OP_LOCK_STATE`](src/wire.rs#L38 "OP_LOCK_STATE") | whether one is set, count, blob |
| 36 [`OP_ROOTS_LOAD`](src/roots_wire.rs#L35 "OP_ROOTS_LOAD") | hand kept release roots to the kernel through the keyring |
| 37 [`OP_ROOTS_STATE`](src/roots_wire.rs#L36 "OP_ROOTS_STATE") | newer roots to keep |

## What it holds

| File | Holds |
|---|---|
| [`src/record.rs`](src/record.rs#L40 "Record") | the verifier record |
| [`src/verify.rs`](src/verify.rs#L45 "make") | derive, make, matches |
| [`src/backoff.rs`](src/backoff.rs#L40 "Gate") | wait after wrong entries |
| [`src/rules.rs`](src/rules.rs#L36 "acceptable") | new passphrase rules |
| [`src/field.rs`](src/field.rs#L23 "Field") | the typed field, wiped on clear and drop |
| [`src/blob.rs`](src/blob.rs#L41 "split") | sealed or plain blob |
| [`src/wire.rs`](src/wire.rs#L39 "OPS"), [`src/roots_wire.rs`](src/roots_wire.rs#L37 "OPS") | keyring frames |
| [`src/wipe.rs`](src/wipe.rs#L21 "secure_zero"), `crypto.rs` | volatile wipe and the shims the kernel Argon2 names |

## Run it

```
cargo test --manifest-path userland/nonos_lock/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the properties are in `userland/lock_proofs` (not run here).

## Limits

- On a machine with no TPM the record is kept on disk unsealed ([`KIND_PLAIN`](src/blob.rs#L26 "KIND_PLAIN")).
- The roots wire carries bytes only; the kernel seal is the only check on them ([`roots_wire.rs:21`](src/roots_wire.rs#L21 "seal")).
