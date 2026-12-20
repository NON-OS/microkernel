# e1000e_proofs

Host proofs for the Intel e1000e Ethernet driver (`capsule_driver_e1000e`:
82574, 82583 and the I217 to I219 PCH parts). The crate mounts the driver
source with `#[path]` and runs it unchanged against host memory and a
modelled register window from `nonos_devmodel`, so `cargo test` exercises the
code the capsule builds ([`src/lib.rs:26`](src/lib.rs#L26 "constants")). No
other crate depends on it; its fuzz targets in `fuzz/` build on it with the
`fuzzing` feature ([`Cargo.toml`](Cargo.toml)).

## What it holds

| Path | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L26 "constants") | mounts the driver modules, and one source check on the OP_RX_PACKET refusal (ledger H-12) |
| [`src/regs.rs`](src/regs.rs#L23 "shipped") | the shipped `Regs`, with a hook that lets a test answer or count one register |
| [`src/init/mod.rs`](src/init/mod.rs#L23 "files"), [`src/setup/mod.rs`](src/setup/mod.rs#L22 "driver"), [`src/server/mod.rs`](src/server/mod.rs#L22 "dispatch") | the bring-up steps, the live state and BAR map, and the server loop, mounted from the driver |
| [`src/model/part.rs`](src/model/part.rs#L35 "Behaviour") | the MAC side of the modelled part: resets, MDIC, ME and ULP |
| [`src/model/phy.rs`](src/model/phy.rs#L34 "Phy") | the PHY behind MDIC, paged, with a silent mode |
| [`src/model/window.rs`](src/model/window.rs#L31 "TARC0_RESET") | BAR0 at power-on for each family |
| [`src/model/memory.rs`](src/model/memory.rs#L31 "RX_RING_PHYS") | the rings in host memory, shared with the fuzz targets |
| [`src/tests/net_reader.rs`](src/tests/net_reader.rs#L6 "frames") | the batch reader of `net.core`, mounted unmodified |
| `libc_shim/` | the `nonos_libc` the crate links on the host ([README](libc_shim/README.md)) |

## What it proves

One concern per test file ([`src/tests/mod.rs`](src/tests/mod.rs#L19 "bring_up_fail_tests")).

| Area | Property | Cite |
|---|---|---|
| ID table | every listed ID lands in the family of its Linux board, once; IDs of other drivers are not claimed | [ids](src/tests/ids_tests.rs#L37 "every_listed_id_classifies_to_its_board_and_only_once"), [scope](src/tests/ids_scope_tests.rs#L23 "ids_of_other_drivers_are_not_claimed") |
| BAR map | a BAR0 shorter than the registers the bring-up writes gives the claim back | [discover](src/tests/discover_tests.rs#L43 "a_full_register_window_is_taken_and_a_short_one_is_not") |
| Bring-up | an 82574 comes up under a drawn address; a Cannon Lake I219 with its errata; a failure returns every grant and names the step | [82574](src/tests/bring_up_tests.rs#L36 "an_82574_comes_up_under_a_drawn_address_with_autoneg_restarted"), [pch](src/tests/bring_up_pch_tests.rs#L37 "an_i219_on_cannon_lake_comes_up_with_its_errata"), [fail](src/tests/bring_up_fail_tests.rs#L35 "without_entropy_every_grant_goes_back_and_the_step_is_named") |
| Bus Master | on only after a reset with this driver on the rings; off before anything goes back | [bus master](src/tests/bus_master_tests.rs#L53 "bus_mastering_goes_on_only_after_the_reset_and_the_rings"), [predecessor](src/tests/predecessor_tests.rs#L34 "a_part_left_running_is_stopped_and_reset_before_bus_master_goes_on") |
| I219 flush | descriptors left by a previous owner are reset with Bus Master off, never flushed; a teardown flushes its own rings before the reset | [claimed](src/tests/bring_up_flush_tests.rs#L44 "an_i219_claimed_with_descriptors_pending_is_reset_with_bus_master_off_not_flushed"), [teardown](src/tests/teardown_flush_tests.rs#L35 "an_i219_torn_down_with_rings_pending_is_flushed_before_its_reset") |
| Reset and flag | the PHY reset rides along on PCH parts unless ME blocks it; a flag firmware holds is refused after 100 ms | [reset](src/tests/reset_tests.rs#L38 "a_pch_reset_takes_the_phy_along_and_cleans_up_after_it"), [swflag](src/tests/swflag_tests.rs#L32 "a_free_flag_is_taken_and_given_back") |
| ULP and PHY | ULP left through ME or by the driver; the LANPHYPC toggle; MDIC words match hand-built vectors | [ulp](src/tests/ulp_tests.rs#L36 "with_me_running_it_is_asked_and_waited_for"), [toggle](src/tests/interconnect_toggle_tests.rs#L34 "a_silent_phy_is_power_cycled_then_named"), [mdic](src/tests/mdic_tests.rs#L25 "command_words_match_the_hand_built_vectors") |
| Receive | only a complete, error-free, bounded frame reaches the copy path; a batch stops at its frame and byte limits | [rx](src/tests/rx_tests.rs#L31 "consume_passes_only_complete_error_free_bounded_frames"), [batch](src/tests/rx_batch_limit_tests.rs#L16 "a_full_ring_comes_in_as_few_batches_as_the_frame_limit_allows") |
| Transmit | no post lands on a slot the part owns; a stall with the link up resets the part | [tx](src/tests/tx_tests.rs#L30 "post_fills_the_tail_slot_and_wraps"), [hang](src/tests/tx_hang_tests.rs#L47 "a_transmitter_stalled_with_the_link_up_is_reset_and_its_rings_restarted") |
| IPC boundary | a request that is not one whole known op is refused by status | [runner](src/tests/runner_tests.rs#L28 "hostile_requests_are_refused_by_status") |

The four fuzz targets (`e1000e_rx`, `e1000e_rx_model`, `e1000e_rx_reply`,
`e1000e_rx_reply_model`) feed hostile descriptor write-backs to `consume`,
`take_batch` and the OP_RX_PACKET handler; the properties are listed in the
[fuzz index](../../fuzz/README.md).

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/e1000e_proofs/Cargo.toml
```

Run on 2026-12-14: 82 tests passed, 0 failed. The
[driver page](../../docs/drivers/ethernet/intel-e1000e.md) records 80 on
27 October 2026; tests were added since.

## Limits

The model follows the Intel datasheets and the Linux driver, not one board.
On QEMU the driver got a DHCP lease through the `e1000e` model
([evidence](../../docs/release-evidence/0.9.3/drivers/e1000e/README.md));
no hardware report exists for it
([Ethernet](../../docs/drivers/ethernet/README.md)). A firmware flag
that refuses to stick cannot be modelled over plain memory; that refusal is
checked by reading the source ([`src/tests/swflag_tests.rs`](src/tests/swflag_tests.rs#L32 "a_free_flag_is_taken_and_given_back")).
