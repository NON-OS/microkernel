# capsule_acpi_proofs

Host tests for the pure parts of `userland/capsule_acpi`, the ACPI service on port 4530 ([`userland/capsule_acpi/src/server/run.rs:28`](../capsule_acpi/src/server/run.rs#L28 "SERVICE_PORT")), and for the kernel broker rules it writes through. Every module under test is mounted by `#[path]` from the shipping source, so the code tested is the code that runs [`userland/capsule_acpi_proofs/src/lib.rs:5`](src/lib.rs#L5 "//! Proofs for capsule_acpi"). Its one dependency is `nonos_aml`, for the types the mounted sources take from it [`userland/capsule_acpi_proofs/Cargo.toml:11`](Cargo.toml#L11 "nonos_aml").

## What it mounts

| Shipping source | Mounted at |
|---|---|
| `capsule_acpi/src/server/policy.rs`, which services each op answers | [`userland/capsule_acpi_proofs/src/lib.rs:41`](src/lib.rs#L41 "server/policy.rs") |
| `capsule_acpi/src/aei/rate.rs`, the GPIO event rate of one controller | [`userland/capsule_acpi_proofs/src/lib.rs:45`](src/lib.rs#L45 "aei/rate.rs") |
| `capsule_acpi/src/props/wire*.rs`, the PROPERTIES op wire | [`userland/capsule_acpi_proofs/src/props.rs:19-25`](src/props.rs#L19-L25 "props/wire.rs") |
| `capsule_acpi/src/hotplug/native/*.rs`, the native hot-plug slot | [`userland/capsule_acpi_proofs/src/native.rs:20-36`](src/native.rs#L20-L36 "hotplug/native/fault.rs") |
| `src/hardware/broker/acpi/slot_rule.rs` and `slot_wire.rs`, the kernel MkAcpiSlot rule | [`userland/capsule_acpi_proofs/src/native.rs:28-30`](src/native.rs#L28-L30 "slot_rule.rs") |
| `capsule_acpi/src/serial/bus_key.rs`, `cpu/caps.rs`, `cpu/caps_kernel.rs`, `sys/line_frame.rs`, `power/off/rule.rs`, `boot/pass.rs`, `dpower/wake_sweep.rs` | [`userland/capsule_acpi_proofs/src/lib.rs:13-57`](src/lib.rs#L13-L57 "serial/bus_key.rs") |
| `capsule_acpi/src/cooling/report_rule.rs` and `sys/thermal_word.rs`, when the thermal word is sent, said and powers off | [`userland/capsule_acpi_proofs/src/lib.rs:19-23`](src/lib.rs#L19-L23 "thermal report rule"), [`userland/capsule_acpi_proofs/src/lib.rs:52-55`](src/lib.rs#L52-L55 "thermal_word") |
| `capsule_acpi/src/power/levels_rule.rs`, what a battery reading tells the kernel | [`userland/capsule_acpi_proofs/src/lib.rs:24-25`](src/lib.rs#L24-L25 "power/levels_rule.rs") |
| `capsule_acpi/src/aei/answer.rs`, the GPIO_EVENT request read and the answer to a signal | [`userland/capsule_acpi_proofs/src/lib.rs:9-10`](src/lib.rs#L9-L10 "aei/answer.rs") |
| `capsule_acpi/src/aei/list.rs`, the GPIO_EVENT LIST body | [`userland/capsule_acpi_proofs/src/lib.rs:11-12`](src/lib.rs#L11-L12 "aei/list.rs") |
| `capsule_acpi/src/buttons/lid_rule.rs`, when the lids are read and what the kernel is told | [`userland/capsule_acpi_proofs/src/lib.rs:28-29`](src/lib.rs#L28-L29 "buttons/lid_rule.rs") |
| `capsule_acpi/src/server/protocol.rs` and `release/rule.rs`, the power-only build | [`userland/capsule_acpi_proofs/src/release.rs:22-24`](src/release.rs#L22-L24 "server/protocol.rs") |
| `capsule_acpi/src/cooling/ceilings.rs` | [`userland/capsule_acpi_proofs/src/ceilings_tests.rs:21`](src/ceilings_tests.rs#L21 "cooling/ceilings.rs") |
| `capsule_acpi/src/host/spaces.rs` and `host/told.rs` | [`userland/capsule_acpi_proofs/src/spaces_tests.rs:21-23`](src/spaces_tests.rs#L21-L23 "host/spaces.rs") |
| `capsule_acpi/src/backlight/engine_rule.rs` | [`userland/capsule_acpi_proofs/src/off_tests.rs:22`](src/off_tests.rs#L22 "engine_rule.rs") |
| `capsule_acpi/src/sleep/shutdown_say.rs` and the kernel `sleep_request.rs` and `s5_choice.rs` | [`userland/capsule_acpi_proofs/src/shutdown_kit.rs:21-23`](src/shutdown_kit.rs#L21-L23 "shutdown_say.rs"), [`userland/capsule_acpi_proofs/src/shutdown_say_tests.rs:26`](src/shutdown_say_tests.rs#L26 "s5_choice.rs") |

Some tests also read shipping source as text with `include_str!` and hold where a call or a gate stands: the log framing [`userland/capsule_acpi_proofs/src/line_frame_tests.rs:27`](src/line_frame_tests.rs#L27 "include_str"), the power-off owner [`userland/capsule_acpi_proofs/src/off_owner_tests.rs:21-26`](src/off_owner_tests.rs#L21-L26 "const MK"), the SCI claim [`userland/capsule_acpi_proofs/src/off_restart_tests.rs:37-38`](src/off_restart_tests.rs#L37-L38 "const CLAIM"), the region dispatch [`userland/capsule_acpi_proofs/src/spaces_tests.rs:29`](src/spaces_tests.rs#L29 "const REGION"), the route of each Notify [`userland/capsule_acpi_proofs/src/notify_route_tests.rs:23`](src/notify_route_tests.rs#L23 "const NOTIFY") and the 21 gate sites of the power-only build [`userland/capsule_acpi_proofs/src/release/sites.rs:37`](src/release/sites.rs#L37 "pub const SITES").

## What the tests hold

| Property | Test |
|---|---|
| Every op answers only the services named for it; any other admitted service, a sender owning nothing and pid 0 are refused; an op nobody is named for refuses everyone | [`userland/capsule_acpi_proofs/src/policy_tests.rs:44`](src/policy_tests.rs#L44 "fn each_op_answers_its_services_and_no_other") |
| A named service that no one runs admits no one | [`userland/capsule_acpi_proofs/src/policy_tests.rs:61`](src/policy_tests.rs#L61 "fn a_service_no_one_runs_admits_no_one") |
| The per-op table, op by op; DEVICE_POWER, PROPERTIES, GPIO_EVENT and QUIRKS are left to the kernel holder test | [`userland/capsule_acpi_proofs/src/policy_table_tests.rs:22`](src/policy_table_tests.rs#L22 "fn the_table_the_lead_set") |
| Thread group 0 is no group; pid 0 is never a sender nor an owner | [`userland/capsule_acpi_proofs/src/policy_group_tests.rs:33-46`](src/policy_group_tests.rs#L33-L46 "fn a_group_of_zero_is_no_group") |
| A worker thread of a named service is admitted for the ops of its process, and only those | [`userland/capsule_acpi_proofs/src/thread_tests.rs:44-52`](src/thread_tests.rs#L44-L52 "fn a_worker_thread_of_a_named_service_is_admitted") |
| 64 events a second per controller are admitted ([`userland/capsule_acpi/src/aei/rate.rs:22`](../capsule_acpi/src/aei/rate.rs#L22 "pub const PER_SECOND")), the next refused and counted, a new second or an earlier clock starts afresh | [`userland/capsule_acpi_proofs/src/rate_tests.rs:24-37`](src/rate_tests.rs#L24-L37 "fn a_second_holds_per_second_events") |
| A PROPERTIES tree with every value kind and nested nodes reads back as written | [`userland/capsule_acpi_proofs/src/props_tests.rs:58`](src/props_tests.rs#L58 "fn a_tree_reads_back_as_written") |
| The writer refuses nodes nested `MAX_LEVELS` deep, packages past depth 4, more than 64 properties, a name past 255 bytes and a wire past 16 KiB ([`userland/capsule_acpi/src/props/wire.rs:32-35`](../capsule_acpi/src/props/wire.rs#L32-L35 "pub const MAX_WIRE")); a name length is one byte ([`userland/capsule_acpi/src/props/wire.rs:22`](../capsule_acpi/src/props/wire.rs#L22 "length u8")) | [`userland/capsule_acpi_proofs/src/props_tests.rs:66`](src/props_tests.rs#L66 "fn limits_refuse_the_tree") |
| The reader refuses every truncation, a trailing byte, an unknown value kind, a count past 64 and packages too deep | [`userland/capsule_acpi_proofs/src/props_tests.rs:81`](src/props_tests.rs#L81 "fn malformed_bytes_are_refused") |
| Both firmware forms of one bus controller give the same key; the PCI form alone is no key | [`userland/capsule_acpi_proofs/src/bus_key_tests.rs:34-55`](src/bus_key_tests.rs#L34-L55 "fn both_forms_of_one_controller_are_one_key") |
| A processor `_OSC` bit is asked only when its kernel feature is present | [`userland/capsule_acpi_proofs/src/caps_tests.rs:37-50`](src/caps_tests.rs#L37-L50 "fn a_bit_only_with_its_feature") |
| Cooling ceilings: the lowest limit wins, a lifted limit returns to 100, only changes are sent | [`userland/capsule_acpi_proofs/src/ceilings_tests.rs:27-52`](src/ceilings_tests.rs#L27-L52 "fn the_lowest_limit_wins") |
| Only memory, ports, PCI config and EC space are reached; EC space is 256 single bytes; each refused region is told once, 64 at most ([`userland/capsule_acpi/src/host/told.rs:24`](../capsule_acpi/src/host/told.rs#L24 "pub const BOUND")) | [`userland/capsule_acpi_proofs/src/spaces_tests.rs:32-58`](src/spaces_tests.rs#L32-L58 "fn only_four_spaces_are_reached") |
| Each log line ends in its own newline and fits the 256 bytes a call of the kernel ([`userland/capsule_acpi/src/sys/log.rs:14`](../capsule_acpi/src/sys/log.rs#L14 "const MAX: usize = 256")) | [`userland/capsule_acpi_proofs/src/line_frame_tests.rs:12-26`](src/line_frame_tests.rs#L12-L26 "fn a_line_ends_in_its_newline") |
| The first publish flag goes up exactly once, after all four steps, over every order with repeats | [`userland/capsule_acpi_proofs/src/pass_tests.rs:41`](src/pass_tests.rs#L41 "fn up_exactly_once_and_only_after_every_step") |
| Hot-plug slot paths: a probe after `READY_MS` up, a link that never comes let go, a departure after its debounce, power for an unpowered slot | [`userland/capsule_acpi_proofs/src/native_slot_tests.rs:31-68`](src/native_slot_tests.rs#L31-L68 "fn a_card_is_probed_once_up_for_ready_ms") |
| The attention button ejects after `BUTTON_MS` unless pressed again | [`userland/capsule_acpi_proofs/src/native_button_tests.rs:26`](src/native_button_tests.rs#L26 "fn the_button_ejects_after_its_window_unless_pressed_again") |
| A power fault and an open latch hold the slot off | [`userland/capsule_acpi_proofs/src/native_fault_tests.rs:31-58`](src/native_fault_tests.rs#L31-L58 "fn a_fault_departs_cuts_power") |
| The power word touches only power and its indicator; the kernel writes the word the capsule meant | [`userland/capsule_acpi_proofs/src/native_regs_tests.rs:27-48`](src/native_regs_tests.rs#L27-L48 "fn the_power_word_touches_power") |
| Over long arbitrary poll walks and every capability mix, every act is earned | [`userland/capsule_acpi_proofs/src/native_walk_tests.rs:37`](src/native_walk_tests.rs#L37 "fn every_act_is_earned") |
| Every armed wake is undone when its claim ends by release, exit or departure, against a model of the kernel claim test | [`userland/capsule_acpi_proofs/src/wake_sweep_tests.rs:26-57`](src/wake_sweep_tests.rs#L26-L57 "fn nothing_is_disarmed_while_every_claim_holds"), [`userland/capsule_acpi_proofs/src/wake_model.rs:17`](src/wake_model.rs#L17 "//! A model of the kernel") |
| A button press powers off only past the boot guard and outside the debounce; a stuck status bit never does | [`userland/capsule_acpi_proofs/src/off_tests.rs:42-63`](src/off_tests.rs#L42-L63 "fn a_press_powers_off_only_past_the_guard") |
| A battery is critical only while discharging; the fixed button is the FADT one unless flagged | [`userland/capsule_acpi_proofs/src/off_levels_tests.rs:24-38`](src/off_levels_tests.rs#L24-L38 "fn critical_batteries") |
| `power.off` belongs to `capsule_power`: `capsule_acpi` neither declares it nor serves a POFF frame | [`userland/capsule_acpi_proofs/src/off_owner_tests.rs:29-40`](src/off_owner_tests.rs#L29-L40 "fn capsule_acpi_holds_no_power_off_name") |
| In the power-only build every image ships, a short press of the power button, fixed or a Notify 0x80, goes to the shell as its Power key and never asks the power-off itself | [`userland/capsule_acpi_proofs/src/off_route_tests.rs:19`](src/off_route_tests.rs#L19 "fn a_press_in_every_image_is_the_shells_power_key") |
| A restart has no boot guard; the SCI line is opened once bound and the button taken after | [`userland/capsule_acpi_proofs/src/off_restart_tests.rs:27-54`](src/off_restart_tests.rs#L27-L54 "fn a_restart_has_no_boot_guard") |
| The `\_S5` line says the path the kernel write takes, for every pair to 9/9 | [`userland/capsule_acpi_proofs/src/shutdown_say_tests.rs:33`](src/shutdown_say_tests.rs#L33 "fn the_line_says_the_path_the_write_takes") |
| The thermal word is sent when it changes, once a minute when it does not, and at every reading while a zone is critical; said when the trip points reached change; a zone first critical powers off once | [`userland/capsule_acpi_proofs/src/report_rule_tests.rs:38-66`](src/report_rule_tests.rs#L38-L66 "fn an_unchanged_word_waits_a_minute_and_a_changed_one_does_not") |
| A low battery is told once each time it starts; a critical one powers off as it starts, and is sent at every reading while it lasts and once as it ends | [`userland/capsule_acpi_proofs/src/levels_rule_tests.rs:28-45`](src/levels_rule_tests.rs#L28-L45 "fn low_is_told_once_each_time_it_starts") |
| The GPIO_EVENT LIST body: a count, then five octets a pin with every flag in its own bit, and no more than 101 pins, which fill a 512-octet reply | [`userland/capsule_acpi_proofs/src/aei_list_tests.rs:28-60`](src/aei_list_tests.rs#L28-L60 "fn each_pin_is_five_octets_after_the_count") |
| A GPIO_EVENT request: the verb and controller first, LIST with or without a pin, SIGNAL only with one; each outcome of the method of the pin answered with what ran, ENOENT or EIO | [`userland/capsule_acpi_proofs/src/aei_answer_tests.rs:34-60`](src/aei_answer_tests.rs#L34-L60 "fn the_verb_and_controller_come_first_and_a_short_request_is_none") |
| The lids read every two seconds while there is one; open when any lid reads open, an unread lid counting for nothing; the kernel told only a state it does not have | [`userland/capsule_acpi_proofs/src/lid_rule_tests.rs:24-48`](src/lid_rule_tests.rs#L24-L48 "fn a_lid_is_read_every_two_seconds_and_no_lid_never") |
| Power-only build: every one of the 17 parts is gated, every acting op answers EPERM, every image builds it | [`userland/capsule_acpi_proofs/src/release/tests.rs:33-69`](src/release/tests.rs#L33-L69 "fn every_part_is_gated_on_in_full") |

Every image builds the capsule with the `release-power-only` feature [`userland/capsule_acpi/Capsule.mk:24`](../capsule_acpi/Capsule.mk#L24 "CAPSULE_CARGO_FEATURES").

## Run it

```sh
cd userland/capsule_acpi_proofs && cargo test --release
nix build .#checks.x86_64-linux.proofs-capsule_acpi_proofs -L
```

`nix flake check` runs it as `proofs-capsule_acpi_proofs`: every `userland/*_proofs` crate with a `Cargo.lock` is a proof lane [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="). The lane runs `cargo test --release` with overflow checks on [`tools/nix/checks.nix:151`](../../tools/nix/checks.nix#L151 "cargo test --frozen --release --config"), then clippy with `-D warnings` over all targets [`tools/nix/checks.nix:112`](../../tools/nix/checks.nix#L112 "cargo clippy --frozen --release --all-targets"). See [the flake checks page](../../docs/build/nix-flake-checks.md).

The PROPERTIES wire is also fuzzed: [`fuzz/`](fuzz/README.md) holds the
`props` target, run nightly from `fuzz/targets.json`.
