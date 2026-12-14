# rtl8153_proofs

Host proofs for the Realtek RTL8153 USB Ethernet driver. The shipped `rtl` module of [`capsule_driver_rtl8153`](../capsule_driver_rtl8153/README.md) is mounted by `#[path]` ([`lib.rs:8`](src/lib.rs#L8 "rtl")) and binds a modelled RTL8153 or RTL8153B, its registers behind vendor control transfers as Linux v6.12 `r8152.c` reaches them, on the scripted bus of [`usbnet_proofs`](../usbnet_proofs/README.md) ([`Cargo.toml:18`](Cargo.toml#L18 "usbnet_proofs")). It shows the bind order, that every wait ends within its budget, that the chip address is never read, and that frames in and out stay inside their transfers. No other crate depends on it; the flake runs it as `proofs-rtl8153_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`chip/`](src/chip/mod.rs#L2 "RTL8153") | the modelled chip: dword register file per block, PHY behind its window, bits the chip sets itself after a few looks, every access logged |
| [`chip/vendor.rs`](src/chip/vendor.rs#L2 "r8152") | vendor requests held to the shape `r8152.c` sends; anything else STALLs |
| [`adapter.rs`](src/adapter.rs#L2 "descriptors") | descriptors written here, not dumped from a device: vendor configuration 1, CDC-ECM configuration 2 |
| [`glue.rs`](src/glue.rs#L3 "counted"), [`helpers.rs`](src/helpers.rs#L2 "Binding") | interface holds and counted pauses; binding and link-up helpers |

## What it proves

| Area | Property | Tests |
|---|---|---|
| Ids and bind | the sixteen listed ids only, checked by hand against Linux v6.12; vendor configuration found wherever it sits; a held interface stops the bind | [`config_tests.rs:33`](src/config_tests.rs#L33 "the_listed_ids_are_the_sixteen_and_no_other_realtek_part"), [`bind_tests.rs:57`](src/bind_tests.rs#L57 "an_interface_another_driver_holds_stops_the_bind_before_configuring") |
| Version | each RTL8153 and RTL8153B code taken by name, every other refused, the read tried three times and no more | [`version_tests.rs:14`](src/version_tests.rs#L14 "each_rtl8153_and_rtl8153b_code_is_taken_as_its_chip"), [`retry_tests.rs:10`](src/retry_tests.rs#L10 "the_version_read_is_tried_three_times_then_given_up") |
| Order | settings loaded before the PHY, the address written only while its register is writable, every frame refused before each MAC reset | [`order_tests.rs:15`](src/order_tests.rs#L15 "the_wake_waits_for_the_settings_then_powers_the_phy_then_waits_for_it"), [`:30`](src/order_tests.rs#L30 "the_address_is_written_unlocked_then_locked_before_the_mac_starts") |
| Waits | a wait that must end stops the bind with `ETIMEDOUT` after its bound; a whole bind fits the budget `nonos_usbnet` gives; a link change holds the service thread at most a fifth of a second | [`bound_tests.rs:29`](src/bound_tests.rs#L29 "a_wait_that_must_end_stops_the_bind_by_name_after_its_bound"), [`budget_tests.rs:31`](src/budget_tests.rs#L31 "a_bind_run_to_every_bound_fits_its_budget"), [`:44`](src/budget_tests.rs#L44 "a_link_change_holds_the_service_thread_a_fifth_of_a_second_at_most") |
| Privacy | the drawn address is served and the chip own address never read | [`privacy_tests.rs:11`](src/privacy_tests.rs#L11 "the_drawn_address_is_served_and_the_chips_own_never_read") |
| Link | receive stays gated until the link is up; the link follows the link word | [`gate_tests.rs:9`](src/gate_tests.rs#L9 "receive_stays_gated_and_off_until_the_link_is_up"), [`link_tests.rs:13`](src/link_tests.rs#L13 "the_link_reads_down_from_bind_and_follows_the_word") |
| Receive | the descriptor walk on hand-built and hostile transfers never gives a byte from outside them; frames over 1514 bytes are dropped and counted | [`rx_tests.rs:52`](src/rx_tests.rs#L52 "a_packet_past_the_bytes_that_came_breaks_the_walk"), [`rx_fuzz_tests.rs:50`](src/rx_fuzz_tests.rs#L50 "hostile_transfers_never_give_a_byte_from_outside_them"), [`count_tests.rs:22`](src/count_tests.rs#L22 "a_frame_over_1514_bytes_is_dropped_whatever_room_the_caller_gives") |
| Transmit | a frame goes out behind its descriptor; lengths outside 14 to 1514 are refused before any transfer | [`tx_tests.rs:13`](src/tx_tests.rs#L13 "a_frame_goes_out_behind_its_descriptor"), [`:25`](src/tx_tests.rs#L25 "lengths_outside_a_frame_or_the_buffer_are_refused") |
| Registers | every step names a register it fits; each width writes its lanes with their enables | [`table_tests.rs:36`](src/table_tests.rs#L36 "every_step_names_a_register_it_fits"), [`ocp_tests.rs:28`](src/ocp_tests.rs#L28 "each_width_writes_its_lanes_with_their_enables") |

Other files cover stalls, FIFO drain, PHY paging, speed-dependent timers and the state of a bound chip.

## Run it

```sh
cargo test --manifest-path userland/rtl8153_proofs/Cargo.toml
```

Run on 2026-12-14: 55 passed, 0 failed, matching [USB network](../../docs/drivers/ethernet/usb-net.md).

## Limits

- The chip is a model and the descriptors are written by hand; the driver has not been booted on hardware and is held from the Standard image ([Ethernet matrix](../../docs/hardware/matrix-ethernet.md)).
