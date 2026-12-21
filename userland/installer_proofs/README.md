# installer_proofs

Host proofs for the load and package handlers of
[`capsule_installer`](../capsule_installer/README.md). Two integration test
targets mount the real handler sources with `#[path]`; host stand-ins replace
only the syscalls, the installer pid, the kernel service registry and the vfs
client ([`Cargo.toml`](Cargo.toml), [`src/lib.rs`](src/lib.rs)). The library
itself holds nothing. It uses `nonos-pack-core` to lay out real NOS1 packages
and pins `blake3` 1.8.6. No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`tests/handlers_host.rs`](tests/handlers_host.rs#L32 "handlers") | the load and pkg handlers, driven through their request frames |
| [`tests/parts_host.rs`](tests/parts_host.rs#L29 "artifacts") | the `Artifacts` reader of the load handler on its own |
| [`tests/support/packages.rs`](tests/support/packages.rs#L20 "MAX_PACKAGE") | NOS1 packages as `nonos-pack` lays them out: header, four entries, sections, a two-signature trailer |
| [`tests/support/caps_of.rs`](tests/support/caps_of.rs#L24 "CAPS_OF_SPAWN_WINDOW"), [`verify.rs`](tests/support/verify.rs#L28 "NAME") | stand-ins for `mk_caps_of` and `mk_capsule_verify`, each call kept |
| [`tests/support/syscall.rs`](tests/support/syscall.rs#L25 "tag") | the syscall bridge under the real `capsule_load.rs` |
| [`tests/support/store.rs`](tests/support/store.rs#L28 "ERR_INVALID"), [`clients.rs`](tests/support/clients.rs#L19 "vfs") | vfs stat, lookup, install, uninstall and read over one store |
| [`tests/support/clock.rs`](tests/support/clock.rs#L31 "mk_uptime_ms") | the monotonic clock of libc, at a time each test sets |

## What it proves

| Property | Cite |
|---|---|
| Each package op refuses a sender the kernel says lacks the right, and the dispatcher gates before any op (S-13b) | [gate](tests/handlers_host/gate_tests.rs#L32 "each_package_op_needs_a_launcher_and_asks_about_its_own_sender") |
| With the `nonos-staged-load` feature, tested in its own lane, the four store artifacts of a launcher are read with its image at most 16 MiB in a mapping of its own, unmapped after the load, and each record one byte past its kernel bound; without it all four one byte past `MAX_ARTIFACT`, as on main; any other sender one byte past the length vfs gave; one byte past it is refused | [launcher](tests/handlers_host/load_by_name_read_tests.rs#L58 "a_launcher_has_its_image_mapped_and_each_record_read_one_byte_past_its_bound"), [other](tests/handlers_host/load_by_name_read_tests.rs#L70 "any_other_sender_has_each_artifact_read_one_byte_past_the_length_vfs_gave"), [artifacts](tests/parts_host/artifacts_tests.rs#L34 "read_takes_max_artifact_bytes_and_refuses_one_more"), [mapped](tests/handlers_host/load_mapped_tests.rs#L52 "a_launcher_image_is_loaded_from_its_mapping_and_unmapped_after_the_load"), [records](tests/parts_host/artifacts_staged_tests.rs#L37 "the_record_caps_are_the_record_bounds_of_the_kernel") |
| A spawned capsule is attributed to the sender pid, never to a pid in the payload; the args, a start header with them, reach the load as sent | [on behalf](tests/handlers_host/load_by_name_tests.rs#L25 "on_behalf_of_is_the_sender_pid_and_never_the_payload"), [header](tests/handlers_host/load_by_name_tests.rs#L61 "a_start_header_in_the_args_reaches_the_load_as_sent") |
| A refused load is told to its sender with its reason, and to no one else | [outcome](tests/handlers_host/load_outcome_tests.rs#L42 "a_refused_load_is_told_to_its_sender_with_its_reason_and_to_no_one_else") |
| ADR 0004 rules 1 to 3: a sender without SpawnWindow is refused EPERM with no read for an image over 16 MiB or a record past its kernel bound; a directory, a failed lookup or a file grown since its stat is EINVAL; with less in the shared bucket than any load costs a load is EAGAIN with no vfs call, and one whose lengths, each plus one byte, do not fit is EAGAIN with no read; 64 senders at one instant read at most 32 MiB; the bucket refills at 32 MiB a second and never on a clock going backward; a launcher is never charged | [EPERM](tests/handlers_host/load_gate_tests.rs#L31 "a_sender_without_spawn_window_asking_for_an_image_of_30_mib_is_eperm_with_no_read"), [record](tests/handlers_host/load_gate_tests.rs#L62 "a_record_past_its_kernel_bound_is_eperm_before_any_charge_or_read"), [launcher](tests/handlers_host/load_gate_tests.rs#L73 "a_launcher_is_never_charged_and_still_loads_with_the_budget_spent"), [grown](tests/handlers_host/load_gate_tests.rs#L87 "a_file_grown_between_stat_and_read_is_refused_never_read_past"), [dir](tests/handlers_host/load_gate_tests.rs#L97 "a_directory_or_a_failed_lookup_is_einval_with_no_read"), [spent](tests/handlers_host/load_share_tests.rs#L31 "with_the_budget_spent_a_load_is_eagain_with_no_vfs_call_at_all"), [least](tests/handlers_host/load_share_tests.rs#L43 "with_less_left_than_any_load_costs_a_load_is_eagain_before_any_lookup"), [fit](tests/handlers_host/load_share_tests.rs#L53 "a_load_whose_lengths_do_not_fit_the_rest_is_eagain_before_any_read"), [plus one](tests/handlers_host/load_share_tests.rs#L66 "a_load_is_charged_one_byte_past_each_length"), [64 senders](tests/handlers_host/load_share_tests.rs#L77 "loads_of_16_mib_from_64_senders_read_at_most_32_mib_at_once"), [12 MiB](tests/handlers_host/load_share_tests.rs#L90 "loads_of_12_mib_from_three_senders_at_once_serve_exactly_two"), [adds up](tests/handlers_host/load_budget_tests.rs#L34 "charges_add_up_and_one_that_does_not_fit_takes_nothing"), [refill](tests/handlers_host/load_budget_tests.rs#L44 "the_bucket_refills_at_the_budget_a_second_and_holds_no_more_than_the_budget"), [backward](tests/handlers_host/load_budget_tests.rs#L55 "a_clock_that_goes_backward_refills_nothing") |
| A sender naming no capability set gets the manifest set; the installer reads the manifest head with the kernel layout | [own caps](tests/handlers_host/own_caps_tests.rs#L54 "a_sender_naming_no_set_gets_the_manifest_s_own"), [layout](tests/handlers_host/own_caps_glue_tests.rs#L33 "the_installer_reads_the_head_with_the_kernel_s_layout") |
| `pkg_query` reads a 16 MiB package whole and verified; one byte more is refused unverified | [query](tests/handlers_host/pkg_query_tests.rs#L35 "a_package_of_max_package_bytes_is_read_whole_and_verified") |
| `pkg_commit` installs a verified package whole, and refuses one whose digest is not the committed one | [commit](tests/handlers_host/pkg_commit_tests.rs#L29 "a_verified_package_of_max_package_bytes_is_installed_whole") |
| A committed package loads by name; a name a running service holds is not installed | [installed](tests/handlers_host/pkg_installed_tests.rs#L38 "a_committed_package_loads_by_name_from_its_verified_sections") |
| The op table is 1 to 8; op 3, `OP_LOAD_FROM_STORE`, is retired and refused with `EINVAL` | [ops](tests/handlers_host/protocol_tests.rs#L30 "the_op_table_is_one_to_eight_with_the_loads_at_three_and_four"), [retired](tests/handlers_host/retired_tests.rs#L31 "op_3_is_refused_and_loads_nothing") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/installer_proofs/Cargo.toml
```

Run on 2026-12-21: 52 tests passed, 0 failed.

## Limits

The kernel side of `capsule_load`, `mk_capsule_verify` and `mk_caps_of` is a
stand-in with a set answer, so the signature and admission checks of the
kernel are not run here. The real store and vfs capsules are not booted.
