# nonos_ucsi_proofs

`nonos_ucsi_proofs` runs [nonos_ucsi](../nonos_ucsi/README.md), its sources mounted by path, against a model PPM that can be slow, stick, refuse a command or notify without end ([`lib.rs:17`](src/lib.rs#L17 "nonos_ucsi")). The [`Model`](src/model.rs#L25 "Model") completes a command after `delay` refreshes, or never when `stuck`, shows queued connector changes one at a time until acknowledged, and counts every refresh, pause and command ([`model.rs:17`](src/model.rs#L17 "PPM")).

## What it proves

| File | Property | Cite |
|---|---|---|
| `decode_tests.rs` | every CCI field, command word and reply field | [`every_cci_field`](src/tests/decode_tests.rs#L25 "every_cci_field") |
| `session_tests.rs` | start walks every connector; a change is read and acknowledged; a slow PPM is waited for; a refused status leaves the port unknown, not the session | [`start_walks_every_connector`](src/tests/session_tests.rs#L31 "start_walks_every_connector") |
| `stuck_tests.rs` | a PPM stuck from the start costs one bounded wait; stuck mid-session then back; three failed walks stop the session | [`three_failed_walks_and_the_session_stops`](src/tests/stuck_tests.rs#L49 "three_failed_walks_and_the_session_stops") |
| `storm_tests.rs` | a flood is read at a bounded rate; after the quiet every connector is read once; a connector with no port is dropped | [`a_flood_is_read_at_a_bounded_rate`](src/tests/storm_tests.rs#L24 "a_flood_is_read_at_a_bounded_rate") |
| `pdo_tests.rs` | every kind of offer decodes; a request reads against the offer it names, refused for a position no offer holds | [`every_kind_of_offer_decodes`](src/tests/pdo_tests.rs#L29 "every_kind_of_offer_decodes") |
| `offered_tests.rs` | offers read four to a command, only from a Power Delivery charger; a refused read keeps the status | [`only_a_power_delivery_charger_is_asked`](src/tests/offered_tests.rs#L47 "only_a_power_delivery_charger_is_asked") |

## Run it

```
cargo test --manifest-path userland/nonos_ucsi_proofs/Cargo.toml
```

Run here on 2026-12-14: 18 tests passed, 0 failed.

## Limits

- The model encodes the same recalled, unverified UCSI layout as the crate, so the tests hold the logic, not agreement with real firmware.
