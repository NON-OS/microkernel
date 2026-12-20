# igc_proofs

Host proofs for the Intel igc Ethernet driver (`capsule_driver_igc`, I225 and
I226). The driver files are compiled here through `#[path]`, unmodified, over
the [libc shim](libc_shim/README.md), and run against a register window in
host memory with a modelled part where a handshake needs one
([`src/lib.rs:31`](src/lib.rs#L31 "constants")). QEMU has no I225 or I226
model, so these tests are the only run of this code off hardware
([`Cargo.toml`](Cargo.toml)). No other crate depends on it; the fuzz targets
in `fuzz/` build on it with the `fuzzing` feature.

## What it holds

| Path | Role |
|---|---|
| [`src/regs.rs`](src/regs.rs#L23 "shipped") | the shipped `Regs`, with a hook to answer or count one register |
| [`src/setup/mod.rs`](src/setup/mod.rs#L22 "driver"), [`src/server/mod.rs`](src/server/mod.rs#L21 "dispatch") | the live state, BAR map and release, and the server loop with the transmit watchdog |
| [`src/tests/model.rs`](src/tests/model.rs#L29 "window"), [`src/tests/phy_model.rs`](src/tests/phy_model.rs#L33 "BMCR_POWERED_DOWN") | the BAR0 window with a part thread, and a PHY behind MDIC |
| [`src/tests/held_look.rs`](src/tests/held_look.rs#L29 "TRIES"), [`src/tests/clock_edge.rs`](src/tests/clock_edge.rs#L25 "late_in_a_millisecond") | a part that acts on the driver looks at the clock, for bounds a shared-memory model cannot hold |
| [`src/tests/net_reader.rs`](src/tests/net_reader.rs#L6 "frames") | the batch reader of `net.core`, mounted unmodified |

## What it proves

One concern per test file ([`src/tests/mod.rs`](src/tests/mod.rs#L21 "clock_edge")).

| Area | Property | Cite |
|---|---|---|
| ID table | every `igc_hw.h` id is bound and nothing else; igb and e1000 parts are not taken | [ids](src/tests/id_tests.rs#L42 "every_igc_hw_h_id_is_bound_and_nothing_else") |
| BAR map | a BAR0 shorter than the registers the bring-up writes gives the claim back | [discover](src/tests/discover_tests.rs#L37 "a_full_register_window_is_taken_and_a_short_one_is_not") |
| Bring-up | the part comes up under a drawn address; with no entropy no address or enable is written | [up](src/tests/bring_up_tests.rs#L48 "the_part_comes_up_under_the_drawn_address_and_says_so"), [finish](src/tests/finish_tests.rs#L34 "a_stuck_master_is_logged_and_everything_given_back") |
| Bus Master | on only after a reset with this driver on the rings; a part a dead predecessor left running is stopped first | [bus master](src/tests/bus_master_tests.rs#L52 "bus_mastering_goes_on_only_after_the_reset_and_the_rings"), [predecessor](src/tests/predecessor_tests.rs#L39 "a_part_left_running_is_stopped_and_reset_before_bus_master_goes_on") |
| Reset | `CTRL.RST` never lands while bus mastering; a part that never leaves reset is named on the clock | [order](src/tests/reset_order_tests.rs#L31 "the_reset_never_lands_while_bus_mastering_is_on"), [wait](src/tests/reset_wait_tests.rs#L45 "a_part_that_never_leaves_reset_is_named_on_the_clock") |
| Queues | an enable that never reads back is named once the bound passes, with no slot handed to the part | [enable](src/tests/queue_enable_tests.rs#L56 "a_queue_enable_that_never_reads_back_is_named_on_the_clock") |
| PHY | MDIC words match `igc_defines.h`; a PHY firmware keeps is never written | [mdic](src/tests/mdic_word_tests.rs#L24 "fields_are_the_igc_defines_h_values"), [power](src/tests/power_up_tests.rs#L33 "a_powered_down_phy_is_powered_up_and_the_semaphore_given_back") |
| Link | STATUS decodes speed and duplex, 2500 included | [link](src/tests/link_tests.rs#L31 "status_vectors_including_2500") |
| Receive | only DD and EOP without RXE and 0 < length <= 1514 yields a frame; batches keep net.core limits | [rx](src/tests/rx_fuzz.rs#L37 "consume_passes_only_whole_bounded_error_free_frames"), [batch](src/tests/rx_batch_tests.rs#L25 "the_probe_is_answered_with_the_empty_batch_net_core_takes") |
| Transmit | descriptors match `igc_base.h`; a stall with the link up resets the part and keeps the drawn address | [encode](src/tests/tx_encode_tests.rs#L24 "bits_are_the_igc_base_h_values"), [hang](src/tests/tx_hang_tests.rs#L49 "a_transmitter_stalled_with_the_link_up_is_reset_and_its_rings_restarted"), [mac](src/tests/tx_hang_mac_tests.rs#L37 "a_recovery_keeps_the_station_address_drawn_at_bring_up") |
| Clock | a wait begun late in a millisecond still waits its whole bound | [edge](src/tests/wait_edge_tests.rs#L34 "a_wait_begun_late_in_a_millisecond_still_waits_the_whole_bound") |
| IPC boundary | a request that is not one whole known op is refused by status | [runner](src/tests/runner_tests.rs#L27 "hostile_requests_are_refused_by_status") |

The fuzz targets `igc_rx`, `igc_rx_model`, `igc_rx_reply` and
`igc_rx_reply_model` are listed in the [fuzz index](../../fuzz/README.md).

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/igc_proofs/Cargo.toml
```

Run on 2026-12-14: 89 tests passed, 0 failed. The
[igc page](../../docs/drivers/ethernet/intel-igc.md) still gives 58.

## Limits

No QEMU model and no hardware report exist for this part. A semaphore
another agent never releases is proven only through the wait primitive
`until` ([`src/tests/wait_tests.rs`](src/tests/wait_tests.rs#L30 "a_condition_already_true_returns_at_once")).
