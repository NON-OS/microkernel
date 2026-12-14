# nsh_record_store

`nsh_record_store` keeps nsh/1 session records durably on a host with a filesystem. A [`Store`](src/store.rs#L26 "Store") is a directory the host owns; a [`Keeper`](src/keeper.rs#L29 "Keeper") follows one connection server events and writes that session record and its checkpoints there ([`lib.rs:17`](src/lib.rs#L17 "Durable")). A checkpoint is written only once the record bytes before it are on disk, so a crash leaves a record that checks as far as its last checkpoint, and a second session with the same id is refused, not written over ([`lib.rs:26`](src/lib.rs#L26 "checkpoint")). Its user is `nsh_server_proofs` (its `Cargo.toml`); it builds on `nsh_server` and `nsh_wire`.

```text
<session id in hex>.record   the record bytes, in the order they grew
<session id in hex>.ckpts    every nsh-ckpt/1, end to end, CKPT_LEN each
```

## How it works

- The directory is made owner-only if new and refused if not owner-only, since a record holds every command and, by role flags, its output ([`store.rs:17`](src/store.rs#L17 "owner")).
- The record header arrives before `Started` names the session, so its bytes are held until then, never more than `RECORD_HEADER_MAX` ([`keeper.rs:17`](src/keeper.rs#L17 "header")).
- A host whose keeper fails must stop the session ([`keeper.rs:21`](src/keeper.rs#L21 "keeper")).
- [`CKPT_LEN`](src/lib.rs#L40 "CKPT_LEN") is magic, version and flags (8), session id (16), entry (4), chain (64) and the hybrid signature.

## What it holds

| File | Holds |
|---|---|
| [`src/store.rs`](src/store.rs#L31 "open") | `Store::open`, `paths` |
| [`src/keeper.rs`](src/keeper.rs#L46 "keep") | `Keeper::keep` over server events |
| [`src/files.rs`](src/files.rs#L60 "create_new") | one session file pair, created new and appended in order |

## Run it

```
cargo test --manifest-path userland/nsh_record_store/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; it is exercised by `userland/nsh_server_proofs` (not run here). Record format: [nsh-v1-record-keep](../../docs/nsh/nsh-v1-record-keep.md).

## Limits

- `std` only. No capsule `Cargo.toml` depends on it; only `nsh_server_proofs` does.
- Durability rests on the `sync_all` it calls on each file.
