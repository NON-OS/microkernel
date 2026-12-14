# roster_proofs

Host proofs for the dense CPU index on aarch64: the device tree CPU list laid out with the boot CPU first, and a sweep of the kernel source for every per-CPU index. The kernel file `roster_order.rs` is mounted by `#[path]` ([`lib.rs:5`](src/lib.rs#L5 "roster_order")). It shows that no two running CPUs share an index and that every index fits the per-CPU tables, over trees with gaps in MPIDR, duplicates, a missing boot CPU and more CPUs than the roster holds. No other crate depends on it; the flake runs it as `proofs-roster_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`arrange_tests.rs`](src/arrange_tests.rs#L15 "the_boot_cpu_comes_first_and_the_rest_keep_tree_order") | the layout on hand-written lists |
| [`generated_tests.rs`](src/generated_tests.rs#L15 "the_layout_follows_the_rule_and_no_index_aliases") | seeded lists against the rule written out |
| [`sweep_tests.rs`](src/sweep_tests.rs#L27 "no_aarch64_file_folds_a_cpu_index"), [`users_tests.rs`](src/users_tests.rs#L18 "one_strict_index"), [`hw_id_tests.rs`](src/hw_id_tests.rs#L9 "the_hardware_id_keeps_aff3") | source-text checks over `src/arch/aarch64` and the generic per-CPU tables |

## What it proves

| Property | Test |
|---|---|
| The boot CPU comes first wherever the tree lists it; the rest keep tree order; gaps and Aff3 are kept; a duplicate counts once | [`arrange_tests.rs:15`](src/arrange_tests.rs#L15 "the_boot_cpu_comes_first_and_the_rest_keep_tree_order"), [`:24`](src/arrange_tests.rs#L24 "gaps_and_aff3_are_kept_and_a_duplicate_counts_once") |
| A full roster keeps the boot CPU; a list without it leaves it alone | [`arrange_tests.rs:32`](src/arrange_tests.rs#L32 "a_full_roster_keeps_the_boot_cpu_wherever_it_was_listed"), [`:40`](src/arrange_tests.rs#L40 "a_list_without_the_boot_cpu_leaves_it_alone") |
| On generated lists the layout follows the rule and no index aliases | [`generated_tests.rs:15`](src/generated_tests.rs#L15 "the_layout_follows_the_rule_and_no_index_aliases") |
| No aarch64 file folds a CPU index into a table (`% MAX_CPUS`, `.min(MAX_CPUS - 1)`); the two table sizes are one | [`sweep_tests.rs:27`](src/sweep_tests.rs#L27 "no_aarch64_file_folds_a_cpu_index"), [`:43`](src/sweep_tests.rs#L43 "the_two_table_sizes_are_one") |
| One strict index; a secondary is checked, then registered at its index; every generic table takes the dense index; tree-ordered data goes by tree position | [`users_tests.rs:18`](src/users_tests.rs#L18 "one_strict_index"), [`:34`](src/users_tests.rs#L34 "a_secondary_is_checked_then_registered_at_its_index"), [`:51`](src/users_tests.rs#L51 "every_generic_table_takes_the_dense_index_on_aarch64"), [`:65`](src/users_tests.rs#L65 "tree_ordered_data_goes_through_the_tree_position") |
| The hardware id the GIC compares keeps Aff3 | [`hw_id_tests.rs:9`](src/hw_id_tests.rs#L9 "the_hardware_id_keeps_aff3") |

## Run it

```sh
cargo test --manifest-path userland/roster_proofs/Cargo.toml
```

Run on 2026-12-14: 12 passed, 0 failed.

## Limits

- The sweep and users tests match source text; they do not bring up secondary CPUs.
- See [aarch64](../../docs/architectures/aarch64.md) for SMP status on that architecture.
