# roster_proofs

Host proofs for the dense CPU index on aarch64: the device tree CPU list laid out with the boot CPU first, a sweep of the kernel source for every per-CPU index, and the bring-up of the secondary CPUs on model cores numbered as those of an M5. The kernel file `roster_order.rs` is mounted by `#[path]` ([`userland/roster_proofs/src/lib.rs:14`](src/lib.rs#L14 "roster_order")). It shows that no two running CPUs share an index and that every index fits the per-CPU tables, over trees with gaps in MPIDR, duplicates, a missing boot CPU and more CPUs than the roster holds. No other crate depends on it; the flake runs it as `proofs-roster_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`arrange_tests.rs`](src/arrange_tests.rs#L15 "the_boot_cpu_comes_first_and_the_rest_keep_tree_order") | the layout on hand-written lists |
| [`generated_tests.rs`](src/generated_tests.rs#L15 "the_layout_follows_the_rule_and_no_index_aliases") | seeded lists against the rule written out |
| [`cores.rs`](src/cores.rs#L125 "start"), [`arch/mod.rs`](src/arch/mod.rs#L17 "multicore") | a thread for each core, with its MPIDR_EL1, timer and fast IPI registers, and the kernel files mounted over them: entry, start, roster, tick, `cpu_id`, IPI and FIQ |
| [`sweep_tests.rs`](src/sweep_tests.rs#L27 "no_aarch64_file_folds_a_cpu_index"), [`users_tests.rs`](src/users_tests.rs#L18 "one_strict_index"), [`hw_id_tests.rs`](src/hw_id_tests.rs#L9 "the_hardware_id_keeps_aff3") | source-text checks over `src/arch/aarch64` and the generic per-CPU tables |

## What it proves

| Property | Test |
|---|---|
| The boot CPU comes first wherever the tree lists it; the rest keep tree order; gaps and Aff3 are kept; a duplicate counts once | [`arrange_tests.rs:15`](src/arrange_tests.rs#L15 "the_boot_cpu_comes_first_and_the_rest_keep_tree_order"), [`:24`](src/arrange_tests.rs#L24 "gaps_and_aff3_are_kept_and_a_duplicate_counts_once") |
| EL1 reads the ids of the CPU it runs on: each CPU that may come in at EL2 takes the drop, which writes VPIDR_EL2 and VMPIDR_EL2 from its own | [`el2_ids_tests.rs`](src/el2_ids_tests.rs#L18 "the_drop_gives_el1_the_ids_of_the_cpu_it_runs_on") |
| The drop writes each EL2 register whole that resets to an unknown value, and the three it reads back are named | [`el2_ids_tests.rs`](src/el2_ids_tests.rs "the_drop_writes_each_el2_register_whole") |
| A full roster keeps the boot CPU; a list without it leaves it alone | [`arrange_tests.rs:32`](src/arrange_tests.rs#L32 "a_full_roster_keeps_the_boot_cpu_wherever_it_was_listed"), [`:40`](src/arrange_tests.rs#L40 "a_list_without_the_boot_cpu_leaves_it_alone") |
| The last step of a CPU that stays away is read back as the assembly writes it, with the exception it took; one that took its release and ran nothing, and one outside the roster, are told apart | [`start_record_tests.rs`](src/start_record_tests.rs#L41 "the_assembly_and_the_record_agree") |
| Each step is said where what it names is done | [`start_order_tests.rs`](src/start_order_tests.rs "each_step_is_said_once_what_it_names_is_done") |
| A CPU that reads the id of another is left out, and never takes its index | [`start_order_tests.rs`](src/start_order_tests.rs "a_cpu_that_reads_the_id_of_another_never_takes_its_place") |
| On generated lists the layout follows the rule and no index aliases | [`generated_tests.rs:15`](src/generated_tests.rs#L15 "the_layout_follows_the_rule_and_no_index_aliases") |
| No aarch64 file folds a CPU index into a table (`% MAX_CPUS`, `.min(MAX_CPUS - 1)`); the two table sizes are one | [`sweep_tests.rs:27`](src/sweep_tests.rs#L27 "no_aarch64_file_folds_a_cpu_index"), [`:43`](src/sweep_tests.rs#L43 "the_two_table_sizes_are_one") |
| One strict index; a secondary is checked, then registered at its index; every generic table takes the dense index; tree-ordered data goes by tree position | [`users_tests.rs:18`](src/users_tests.rs#L18 "one_strict_index"), [`:34`](src/users_tests.rs#L34 "a_secondary_is_checked_then_registered_at_its_index"), [`:54`](src/users_tests.rs#L54 "every_generic_table_takes_the_dense_index_on_aarch64"), [`:68`](src/users_tests.rs#L68 "tree_ordered_data_goes_through_the_tree_position") |
| All ten cores run with their own per-CPU block, tick and descriptor, and a fast IPI reaches the core it names and no other, from every core to every other, on either boot core | [`bring_up_tests.rs`](src/bring_up_tests.rs#L67 "all_ten_run_with_their_own_block_tick_and_fast_ipi") |
| A core that is refused, silent, late or without an interrupt controller is named once and left out; the rest run and send it nothing | [`bring_up_tests.rs`](src/bring_up_tests.rs#L135 "a_core_that_does_not_come_up_is_named_and_left_out") |
| A core that stops while it checks in is given up, named, and waited for in no shootdown, whether it comes back or not; one that is only slow is kept | [`bring_up_tests.rs`](src/bring_up_tests.rs#L105 "a_core_that_stops_while_it_checks_in_holds_nobody_up"), [`:123`](src/bring_up_tests.rs#L123 "a_core_still_checking_in_when_the_time_is_up_is_waited_for") |
| The wait for the other cores ends when the time is up, and when the clock has stopped; a clock that moves slowly does not end it | [`checkin_wait_tests.rs`](src/checkin_wait_tests.rs#L10 "the_wait_ends_when_the_time_is_up_and_not_before") |
| A delay, and a wait for the GIC, end by the time while the counter moves and end all the same when it stands still; a delay cut short says so, and a restart through the Apple watchdog waits by it | [`still_counter_tests.rs`](src/still_counter_tests.rs#L21 "a_delay_ends_by_the_time_or_says_the_counter_stands_still"), [`:35`](src/still_counter_tests.rs#L35 "a_gic_that_does_not_answer_is_given_up_when_the_counter_stands_still") |
| On an M5 the scheduler learns the kind of every core; cores that are all alike, or of another maker, have none | [`core_type_tests.rs`](src/core_type_tests.rs#L15 "the_bits_name_the_type") |
| A CPU is up or left out, never both, and what it announces is there first | [`roll_tests.rs`](src/roll_tests.rs#L11 "a_cpu_is_up_or_left_out_never_both") |
| The hardware id the GIC compares keeps Aff3 | [`hw_id_tests.rs:9`](src/hw_id_tests.rs#L9 "the_hardware_id_keeps_aff3") |

## Run it

```sh
cargo test --manifest-path userland/roster_proofs/Cargo.toml
```

Run on 2027-01-02: 40 passed, 0 failed.

## Limits

- The sweep and users tests match source text.
- The model cores are threads of the host. PAC, the MMU, the spin table and the registers of the AIC stand outside the model, and nothing here ran on an M5.
- See [aarch64](../../docs/architectures/aarch64.md) for SMP status on that architecture.
