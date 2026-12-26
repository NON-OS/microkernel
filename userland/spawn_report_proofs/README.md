# spawn_report_proofs

Host proofs that init says its capsules spawned only when none failed. The failure count, the spawn report and the spawn error are the kernel files, mounted by `#[path]` ([`userland/spawn_report_proofs/src/lib.rs:14`](src/lib.rs#L14 "failures")); the console and the two boot stages init closes are stand-ins that keep what was written ([`console.rs:2`](src/console.rs#L2 "console"), [`stages.rs:2`](src/stages.rs#L2 "stages")). It also reads the tree for where the count is kept and for the boot checks that read an incomplete line as a failure. No other crate depends on it; the flake runs it as `proofs-spawn_report_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it proves

| Property | Test |
|---|---|
| The completion marker is printed only when no capsule failed | [`count_tests.rs:22`](src/count_tests.rs#L22 "the_marker_is_printed_only_when_no_capsule_failed") |
| Every boot spawn error is noted before it is logged | [`source_tests.rs:10`](src/source_tests.rs#L10 "every_boot_spawn_error_is_noted_before_it_is_logged") |
| Init ends its spawns with the report and prints no marker itself | [`source_tests.rs:20`](src/source_tests.rs#L20 "init_ends_its_spawns_with_the_report_and_prints_no_marker_itself") |
| A capsule built out of the image is not a failure | [`source_tests.rs:27`](src/source_tests.rs#L27 "a_capsule_built_out_of_the_image_is_not_a_failure") |
| Every boot check fails an incomplete spawn | [`userland/spawn_report_proofs/src/source_tests.rs:43`](src/source_tests.rs#L43 "every_boot_check_fails_an_incomplete_spawn") |

The count is one static for the whole process, so its proof is a single test taken step by step ([`count_tests.rs:3`](src/count_tests.rs#L3 "static")).

## Run it

```sh
cargo test --manifest-path userland/spawn_report_proofs/Cargo.toml
```

Run on 2026-12-14: 5 passed, 0 failed.

## Limits

- The source tests match text in the kernel and boot scripts; they do not boot an image.
- See [spawn bounds](../spawn_bound_proofs/README.md) for the limits a spawn is held to.
