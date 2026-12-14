# shield_wire

What the wallet says to the `nonos.shield` service and what it answers. A request is a sequence number, an operation and its fields; a reply is the sequence number, a status and named values, all UTF-8 text one to a line, so the `no_std` wallet and the `std` shield read them with the same code ([`lib.rs:19`](src/lib.rs#L19 "sequence")). Its users are `capsule_wallet_nonos`, `capsule_shield`, `wallet_proofs` and `shield_wire_proofs`. A value can never forge another line, and every operation refuses any caller but the wallet window ([`callers.rs:18`](src/callers.rs#L18 "DENIED")).

## What it holds

| File | Role |
|---|---|
| [`frame.rs`](src/frame.rs#L17 "eight-byte"), [`frame_reply.rs`](src/frame_reply.rs#L17 "reply") | the eight-byte head, then the text |
| [`values.rs`](src/values.rs#L19 "newline"), [`values_more.rs`](src/values_more.rs#L17 "newest") | `name=value` lines; a newline in a value is written as a space; bulk lists keep the newest that fit |
| [`ops.rs`](src/ops.rs#L17 "operations"), [`status.rs`](src/status.rs#L17 "statuses") | operation and status numbers |
| [`fresh.rs`](src/fresh.rs#L17 "SIGN_FROM_FRESH"), [`fresh_modes.rs`](src/fresh_modes.rs#L17 "OP_FRESH_ADDRESS"), [`shield_fresh.rs`](src/shield_fresh.rs#L16 "SHIELD_FROM_FRESH") | the fields of the fresh-address operations |
| [`hexes.rs`](src/hexes.rs#L17 "hex") | bytes as `0x` hex |
| [`callers.rs`](src/callers.rs#L17 "shield") | the service names allowed to call |

## What it proves

| Property | Test |
|---|---|
| A request and a reply read back as written, with status and values | [`tests.rs:5`](src/tests.rs#L5 "a_request_reads_back_as_it_was_written"), [`:14`](src/tests.rs#L14 "a_reply_reads_back_with_its_status_and_values") |
| A value cannot forge another line | [`tests.rs:27`](src/tests.rs#L27 "a_value_cannot_forge_another_line") |
| A short or unreadable message is refused | [`tests.rs:35`](src/tests.rs#L35 "a_short_or_unreadable_message_is_refused") |
| A finished job keeps its own state under the envelope; a long list keeps its newest that fit | [`tests.rs:41`](src/tests.rs#L41 "a_finished_job_keeps_its_own_state_under_the_envelope"), [`:53`](src/tests.rs#L53 "a_long_list_keeps_its_newest_that_fit") |
| A fresh-address sign request reads back; only a wallet window may call | [`tests_fresh.rs:21`](src/tests_fresh.rs#L21 "a_fresh_sign_request_reads_back_through_the_frame"), [`:41`](src/tests_fresh.rs#L41 "only_a_wallet_window_may_call") |
| No frame or field panics on hostile bytes | [`tests_hostile.rs:24`](src/tests_hostile.rs#L24 "no_frame_or_field_panics_on_hostile_bytes") |

## Run it

```sh
cargo test --manifest-path userland/shield_wire/Cargo.toml
```

Run on 2026-12-14: 9 passed, 0 failed. It is a flake test lane by its manifest ([`Cargo.toml:10`](Cargo.toml#L10 "test-lane")).

## Limits

- It is the wire format only; signing, notes and chain access are in the shield and the wallet.
- No NOX contract is deployed and none has been audited ([NOX](../../docs/nox/README.md)); see also [the wallet](../../docs/using/wallet.md).
