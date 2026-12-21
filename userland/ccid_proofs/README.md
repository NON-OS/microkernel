# ccid_proofs

Host proofs for the CCID smart-card reader driver, [`capsule_driver_ccid`](../capsule_driver_ccid/README.md). Its shipped core (reader finding, bulk messages, the exchange and slot memory) is mounted at the path the driver names, `crate::ccid` ([`src/lib.rs:7`](src/lib.rs#L7 "capsule_driver_ccid")), and runs over the scripted USB bus of [`usbnet_proofs`](../usbnet_proofs) ([`Cargo.toml:16`](Cargo.toml#L16 "nonos_usbnet")). Seeded sweeps generate reader descriptors and lying readers, and each is held to a small independent model. 23 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/reader.rs`](src/reader.rs) | a CCID class descriptor builder |
| [`src/desc_sweep/`](src/desc_sweep/mod.rs) | seeded reader configurations and the rule they are read by |
| [`src/exchange_sweep/`](src/exchange_sweep/mod.rs) | a seeded sweep over one exchange: a bus that lies (too long, bad status, overtime, halt) and the expected end ([`lies.rs:17`](src/exchange_sweep/lies.rs#L17 "TooLong")) |

Sweeps run fewer rounds under Miri ([`rng.rs:28`](src/exchange_sweep/rng.rs#L28 "rounds")).

## What it proves

| File | Property |
|---|---|
| [`reader_tests.rs`](src/reader_tests.rs), [`desc_sweep_tests.rs`](src/desc_sweep_tests.rs) | an APDU reader is found with its slots and slot-change endpoint; TPDU readers and other classes are left; every generated reader is found as its descriptors say ([`desc_sweep_tests.rs:16`](src/desc_sweep_tests.rs#L16 "every_reader_is_found_as_its_descriptors_say")) |
| [`msg_tests.rs`](src/msg_tests.rs) | a command is its header then its data; an answer shorter than its length is none; an ATR is 2 to 33 bytes ([`msg_tests.rs:48`](src/msg_tests.rs#L48 "an_atr_is_two_to_thirty_three_bytes")) |
| [`exchange_tests.rs`](src/exchange_tests.rs) | a late answer to an earlier command is let go; time extensions restart the wait up to their bound; a silent reader runs out of time ([`exchange_tests.rs:29`](src/exchange_tests.rs#L29 "time_extensions_start_the_wait_again_up_to_their_bound")) |
| [`exchange_cut_tests.rs`](src/exchange_cut_tests.rs), [`exchange_halt_tests.rs`](src/exchange_halt_tests.rs) | a cut answer never takes the next message as its data; a halted pipe is cleared and an overlong answer refused ([`exchange_cut_tests.rs:28`](src/exchange_cut_tests.rs#L28 "a_cut_answer_never_takes_the_next_message_as_its_data")) |
| [`exchange_sweep_tests.rs`](src/exchange_sweep_tests.rs) | every sound exchange ends in its own answer; after any lie the exchange ends as the lie leaves it ([`exchange_sweep_tests.rs:47`](src/exchange_sweep_tests.rs#L47 "after_any_lie_the_exchange_ends_as_the_lie_leaves_it")) |
| [`slots_tests.rs`](src/slots_tests.rs), [`notice_sweep_tests.rs`](src/notice_sweep_tests.rs) | a slot change is kept until asked once; only slots the reader has are served; a slot changes only on a whole notice of its own ([`notice_sweep_tests.rs:27`](src/notice_sweep_tests.rs#L27 "every_slot_changes_only_as_a_whole_notice_of_its_own_says")) |
| [`fuzz`](fuzz/README.md) | any reader descriptors and transfers: the lookup never panics or keeps a message size past 4 KiB; the data of a reply is the length it names; a notice marks no slot the reader lacks |

## Run it

```sh
cargo test --manifest-path userland/ccid_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-ccid_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 23 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- No card or reader is exercised; APDUs are not interpreted, only carried.
- TPDU-level readers are not supported, and the tests show they are left alone ([`reader_tests.rs:19`](src/reader_tests.rs#L19 "tpdu_readers_and_readers_without_the_descriptor_are_left")).
