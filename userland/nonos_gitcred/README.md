# nonos_gitcred

`nonos_gitcred` holds every rule for the Git credentials the keyring keeps: a token for one host and one path prefix, released only to the Terminal over https, only while the person has granted the asking workbench that host this boot, and never written anywhere in the clear ([`lib.rs:17`](src/lib.rs#L17 "keyring")). It is pure: the keyring supplies who is asking, the day and the sealing, and this crate decides ([`lib.rs:21`](src/lib.rs#L21 "Pure")). Its users are `capsule_keyring` and `capsule_terminal`, with `gitcred_proofs`, `terminal_line_proofs`, `wallet_proofs`, `seq_wire_proofs` and `demo_screen_proofs` on the host (their `Cargo.toml`).

## How it works

- Release order: caller allowed, scheme `https` only, host and path well formed, then the grant, then the longest matching prefix, then expiry and the clock ([`release`](src/table.rs#L190 "release")). An asker without the grant learns nothing: no entry, an expired one and a clock refusal all answer `NoConsent` ([`table.rs:183`](src/table.rs#L183 "NoConsent")).
- Paths match by whole segments; dot segments, their percent encodings, an encoded slash and an empty segment are refused, not normalised ([`field.rs:20`](src/field.rs#L20 "segments")).
- A sealed blob carries slot and generation; the sealed index says which generation each of the [`SLOTS`](src/table.rs#L30 "SLOTS") 16 slots holds, so an older blob put back does not load ([`index.rs:17`](src/index.rs#L17 "generation")). Generations only grow ([`index.rs:31`](src/index.rs#L31 "next")).
- Every buffer that held the token is wiped when let go ([`client.rs:25`](src/client.rs#L25 "wiped")), with a zeroing the compiler may not drop ([`wipe`](src/wipe.rs#L22 "wipe")).

| Op | Caller | Reply on success |
|---|---|---|
| 40 [`OP_CRED_INDEX`](src/wire.rs#L50 "OP_CRED_INDEX") | desktop_shell | none |
| 41 [`OP_CRED_ENROL`](src/wire.rs#L51 "OP_CRED_ENROL") | desktop_shell | slot, generation, entry blob, index blob |
| 42 [`OP_CRED_LOAD`](src/wire.rs#L52 "OP_CRED_LOAD") | desktop_shell | slot |
| 43 [`OP_CRED_REMOVE`](src/wire.rs#L53 "OP_CRED_REMOVE") | desktop_shell | index blob |
| 45 [`OP_CRED_LIST`](src/wire.rs#L54 "OP_CRED_LIST") | desktop_shell | entries without tokens |
| 46 [`OP_CRED_RELEASE`](src/wire.rs#L55 "OP_CRED_RELEASE") | app.terminal | user, token |

Op 44 is left unused so no older consent frame is read as something else ([`wire.rs:41`](src/wire.rs#L41 "consent")).

## What it holds

| File | Holds |
|---|---|
| [`src/table.rs`](src/table.rs#L79 "Table") | the table, `Asker`, `Refusal`, enrol, load, remove, list, release |
| [`src/field.rs`](src/field.rs#L47 "host") | limits and checks for host, prefix, path, user, token |
| [`src/entry.rs`](src/entry.rs#L32 "Entry") | one credential, wiped on drop |
| [`src/plain.rs`](src/plain.rs#L40 "encode") | the sealed entry layout, version 1 |
| [`src/index.rs`](src/index.rs#L46 "Index") | the sealed generation index |
| [`src/wire.rs`](src/wire.rs#L50 "OP_CRED_INDEX") | ops and frame parsing |
| [`src/client.rs`](src/client.rs#L71 "release_request") | the Terminal side of RELEASE and the `Authorization: Basic` header |
| [`src/wipe.rs`](src/wipe.rs#L22 "wipe") | volatile zeroing |

## Run it

```
cargo test --manifest-path userland/nonos_gitcred/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself. Its rules are held by `userland/gitcred_proofs` (not run here).

## Limits

- Putting back the whole store, blobs and index together, is not caught; a token removed here must also be revoked at the forge ([`index.rs:24`](src/index.rs#L24 "Residual")).
- Expiry trusts the clock; across boots a clock set back can stretch an expiry ([`table.rs:186`](src/table.rs#L186 "clock")).
- The crate root says a token is bound to one workbench and that its rules are tested in `tests/`; the code binds no entry to a workbench ([`entry.rs:19`](src/entry.rs#L19 "workbench")) and the tests are in `gitcred_proofs`.
