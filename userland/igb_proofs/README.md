# igb_proofs

Host proofs for the Intel igb Ethernet driver (`capsule_driver_igb`, 82575 to
I211). The driver files are compiled here through `#[path]`, unmodified, over
the [libc shim](libc_shim/README.md), and run against a register window in
host memory, with a modelled part on a second thread where a handshake needs
one ([`src/lib.rs:17`](src/lib.rs#L17 "igb")). No other crate depends on it;
the fuzz targets in `fuzz/` build on it with the `fuzzing` feature
([`Cargo.toml`](Cargo.toml)).

## What it holds

| Path | Role |
|---|---|
| [`src/setup/mod.rs`](src/setup/mod.rs#L22 "driver"), [`src/server/mod.rs`](src/server/mod.rs#L6 "dispatch") | the live driver state, and the server loop, mounted from the driver |
| [`src/tests/model.rs`](src/tests/model.rs#L29 "window") | a BAR0 window in host memory, with a part on its own thread |
| [`src/tests/phy_model.rs`](src/tests/phy_model.rs#L34 "BMCR_POWERED_DOWN") | an internal PHY behind MDIC that answers only at address 1, as QEMU does |
| [`src/tests/part_model.rs`](src/tests/part_model.rs#L33 "part") | a whole part whose global reset completes |
| [`src/tests/memory.rs`](src/tests/memory.rs#L29 "RX_RING_PHYS") | the rings in host memory |
| [`src/tests/net_reader.rs`](src/tests/net_reader.rs#L6 "frames") | the batch reader of `net.core`, mounted unmodified |

## What it proves

One concern per test file ([`src/tests/mod.rs`](src/tests/mod.rs#L23 "model")).

| Area | Property | Cite |
|---|---|---|
| ID table | every listed id is bound in order and nothing else; igc and e1000 parts are not taken | [ids](src/tests/id_tests.rs#L61 "every_listed_id_is_bound_in_order_and_nothing_else"), [parts](src/tests/part_tests.rs#L27 "the_macs_are_as_observed") |
| Discovery | a copper port is taken before fiber or SerDes; a SerDes port is refused by name and left as found | [copper](src/tests/copper_first_tests.rs#L30 "the_review_names_these_four_as_not_copper"), [refused](src/tests/refused_port_tests.rs#L34 "a_serdes_port_is_refused_by_name_and_left_as_it_was_found") |
| Bring-up | an 82576 comes up under a drawn address; the stage order holds; with no entropy no address is written | [up](src/tests/bring_up_tests.rs#L36 "the_part_comes_up_under_the_drawn_address_and_says_so"), [stages](src/tests/stage_tests.rs#L36 "the_reset_comes_first_and_up_is_reached_once"), [finish](src/tests/finish_tests.rs#L40 "a_stuck_master_is_logged_and_everything_given_back") |
| Reset | `CTRL.RST` is never written while STATUS shows bus mastering; an 82575 without NVM is refused | [order](src/tests/reset_order_tests.rs#L32 "the_reset_never_lands_while_bus_mastering_is_on"), [nvm](src/tests/reset_nvm_tests.rs#L30 "an_82575_with_no_nvm_is_refused_and_one_with_an_nvm_is_not") |
| PHY | MDIC words match the fact sheet; a PHY firmware keeps is never written; `SW_FW_SYNC` uses the bit of this port | [mdic](src/tests/mdic_word_tests.rs#L25 "fields_are_the_fact_sheet_values"), [power](src/tests/power_up_tests.rs#L34 "a_powered_down_phy_is_powered_up_and_the_semaphore_given_back"), [swfw](src/tests/swfw_tests.rs#L36 "the_bit_is_the_ports") |
| Receive | only a DD and EOP descriptor with no error and 0 < length <= 1514 yields a frame; pieces of a long frame are let go | [rx](src/tests/rx_fuzz.rs#L37 "consume_passes_only_whole_bounded_error_free_frames"), [pieces](src/tests/rx_piece_tests.rs#L32 "every_piece_of_a_long_frame_is_let_go_through_its_end") |
| Batch | a batch stops at its frame and byte limits | [batch](src/tests/rx_batch_limit_tests.rs#L16 "a_full_ring_comes_in_as_few_batches_as_the_frame_limit_allows") |
| Transmit | descriptors match `e1000_82575.h`; a short frame is padded to 17 bytes; the ring wraps cleanly over thousands of laps | [encode](src/tests/tx_encode_tests.rs#L24 "bits_are_the_e1000_82575_h_values"), [pad](src/tests/tx_pad_tests.rs#L26 "a_bare_header_is_padded_to_seventeen_bytes"), [wrap](src/tests/tx_wrap_tests.rs#L28 "many_laps_of_post_complete_reclaim_wrap_cleanly") |
| Requests | hostile buffers never panic; only an NNET version 1 header decodes, and one bit off either is refused | [decode](src/tests/decode_fuzz.rs#L32 "hostile_buffers_never_panic_and_only_a_good_header_decodes") |
| Console | every error line quotes the bound the code waits | [text](src/tests/timeout_text_tests.rs#L32 "quoted_bounds_match_the_waits") |

The fuzz targets `igb_rx`, `igb_rx_model`, `igb_rx_reply` and
`igb_rx_reply_model` feed hostile write-backs to the receive path; see the
[fuzz index](../../fuzz/README.md).

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/igb_proofs/Cargo.toml
```

Run on 2026-12-22: 86 tests passed, 0 failed.

## Limits

The model shares memory with the driver, so a queue enable that never reads
back and a semaphore another agent never releases are proven only through
the wait primitive `until` ([`src/tests/wait_tests.rs`](src/tests/wait_tests.rs#L30 "a_condition_already_true_returns_at_once")).
On QEMU (an 82576) the driver got a DHCP lease
([evidence](../../docs/release-evidence/0.9.3/drivers/igb/README.md)); no
hardware report exists ([Ethernet](../../docs/drivers/ethernet/README.md)).
