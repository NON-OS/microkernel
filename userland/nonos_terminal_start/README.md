# nonos_terminal_start

`nonos_terminal_start` is the pair of frames by which the Marketplace window asks the Terminal to start an app built and installed on this machine, by name alone, and the Terminal answers ([`lib.rs:16`](src/lib.rs#L16 "Marketplace")). Both sides link it: `capsule_app_store` and `capsule_terminal`, with `market_proofs` and `demo_screen_proofs` on the host (their `Cargo.toml`). A name is held to the same rule a `nonos dev` manifest holds it to, so it is one folder word, never a path ([`name.rs:16`](src/name.rs#L16 "name")). Pure and `no_std`.

## The frames

All little endian; a frame cut short or with bytes past its body is no frame ([`wire.rs:16`](src/wire.rs#L16 "frames")).

| Frame | Layout |
|---|---|
| request, op [`OP_START`](src/wire.rs#L26 "OP_START") 1 | seq u32, op u16, zero u16, name length u32, name (at most [`NAME_MAX`](src/name.rs#L20 "NAME_MAX") 32) |
| answer, op [`OP_STARTED`](src/wire.rs#L27 "OP_STARTED") 2 | seq u32, op u16, zero u16, status i32 |

[`Status`](src/wire.rs#L35 "Status") is 0 started, -2 not installed, -16 every tab busy, -22 malformed.

## What it holds

| File | Holds |
|---|---|
| [`src/wire.rs`](src/wire.rs#L58 "request") | `request`, `parse_request`, `answer`, `parse_answer` |
| [`src/name.rs`](src/name.rs#L23 "valid") | the name rule |
| [`tests/framing.rs`](tests/framing.rs#L24 "a_request_reads_back_whole") | round trips; cut, padded or foreign frames refused; the name rule equals the manifest rule of `nonos_dev` |

## Run it

```
cargo test --manifest-path userland/nonos_terminal_start/Cargo.toml
```

Run here on 2026-12-14: 5 tests passed, 0 failed.

## Limits

- Framing only; finding the app and opening a tab is the Terminal.
- `nonos dev` end to end on a booted image is row O-R15, open ([os-apps](../../docs/release/0.9.4/os-apps.md)).
