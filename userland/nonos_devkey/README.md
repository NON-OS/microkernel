# nonos_devkey

`nonos_devkey` is the wire of the four keyring developer key ops: op numbers, request framing and reply parsing, for the keyring that answers them and the Terminal that asks ([`wire.rs:16`](src/wire.rs#L16 "keyring")). Its users are `capsule_keyring`, `capsule_terminal`, `devkey_proofs`, `seq_wire_proofs` and `demo_screen_proofs` (their `Cargo.toml`). A frame short of its fields, with a byte past them, or a reply for another request is refused whole. Pure and `no_std`.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Terminal["Terminal"] -->|DEV_PUBLISH proposal| Keyring["keyring"]
    Keyring -->|EINPROGRESS ticket| Terminal
    Keyring -->|asks the person| Strip["kernel strip"]
    Terminal -->|DEV_PUBLISH_DONE ticket| Keyring
    Keyring -->|sealed index| Terminal
    Terminal -->|short or extra bytes| Refused["EINVAL"]
    class Terminal ring3
    class Keyring ring3
    class Strip ring0
    class Refused refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

A request is the keyring header (seq u32, op u16, a zero u16), the caller pid u32, then the body; a reply is seq u32, status i32, then on status 0 the body, all little endian ([`wire.rs:16`](src/wire.rs#L16 "keyring")). The keyring asks the person on the kernel strip before it seals a publish; the caller polls DONE and takes the ask back with WITHDRAW ([`userland/nonos_devkey/src/wire.rs:35`](src/wire.rs#L35 "strip")). The index serial is chosen by the keyring, never the caller ([`userland/nonos_devkey/src/wire.rs:40`](src/wire.rs#L40 "serial")).

| Op | Request body | Reply body |
|---|---|---|
| 60 [`userland/nonos_devkey/src/wire.rs:42`](src/wire.rs#L42 "OP_DEV_KEY") | app name length u32, name (at most [`userland/nonos_devkey/src/wire.rs:57`](src/wire.rs#L57 "APP_MAX") 32) | public key of that app, 32 bytes |
| 61 [`userland/nonos_devkey/src/wire.rs:43`](src/wire.rs#L43 "OP_DEV_PUBLISH") | proposal length u32, proposal | EINPROGRESS, ticket u64 |
| 62 [`userland/nonos_devkey/src/wire.rs:44`](src/wire.rs#L44 "OP_DEV_PUBLISH_DONE") | ticket u64 | EINPROGRESS ticket, or index length u32 and sealed index |
| 63 [`userland/nonos_devkey/src/wire.rs:45`](src/wire.rs#L45 "OP_DEV_PUBLISH_WITHDRAW") | ticket u64 | none |

## What it holds

| File | Holds |
|---|---|
| [`userland/nonos_devkey/src/wire.rs:84`](src/wire.rs#L84 "parse_key") | op numbers and the keyring side parsers `parse_key`, `parse_publish`, `parse_done`, `put_index` |
| [`src/client.rs`](src/client.rs#L52 "key_request") | the Terminal side requests and reply readers `key`, `answer`, `withdrawn`; [`EINVAL`](src/client.rs#L25 "EINVAL") for any mismatched reply |
| [`tests/framing.rs`](tests/framing.rs#L40 "a_key_request_names_the_app_whose_key_it_asks_for") | each request parses on the keyring side; each reply reads back or is refused whole |

## Run it

```
cargo test --manifest-path userland/nonos_devkey/Cargo.toml
```

Run here on 2026-12-14: 6 tests passed, 0 failed. More properties are in `userland/devkey_proofs`.

## Limits

- Framing only: the key derivation, the consent ask and the sealing live in `capsule_keyring`.
- `nonos dev` publish end to end on a booted image is row O-R15, open ([os-apps](../../docs/release/0.9.4/os-apps.md)).
