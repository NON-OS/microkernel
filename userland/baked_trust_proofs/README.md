# baked_trust_proofs

Host proofs of which trust a kernel build may embed. The rules are the kernel build script files themselves, mounted by `#[path]`: `build_baked_trust_rule.rs` and `build_ceiling_rule.rs` ([`src/lib.rs:6`](src/lib.rs#L6 "build_baked_trust_rule"), [`src/lib.rs:13`](src/lib.rs#L13 "build_ceiling_rule")). They show that a release build refuses a test trust set, a policy key, a toolchain records file or an image capability ceiling named at build time, reads no records before it refuses and refuses records its parser refuses, and that a production or release build refuses an image capability ceiling that is absent, short or zero ([`src/ceiling_tests.rs:3`](src/ceiling_tests.rs#L3 "NKA-2026-023")), and that the build bakes no start table row it could not serve (ADR 0024, the start table page). 35 tests pass.

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | the build rules by path, with `build_toolchain_starts_rule.rs` and `build_toolchain_names.rs`; their tests are `starts_tests.rs` (each refusal of a row), `starts_tree_tests.rs` (one tree of its bundle, no name of another tree), `literals_tests.rs` (the name scan reads strings as the compiler does), `starts_rerun_tests.rs` (the build watches and orders the table) and `tool_ceiling_tests.rs` (the ceiling and the image bound of the build are those of the kernel) |
| [`src/refusal_tests.rs`](src/refusal_tests.rs) | `NONOS_BAKED_TRUST_DIR`, `NONOS_DEVICE_POLICY_PUBKEY`, `NONOS_TOOLCHAIN_RECORDS` and `NONOS_IMAGE_CEILING` overrides against the release rule ([`refusal_tests.rs:7`](src/refusal_tests.rs#L7 "NONOS_BAKED_TRUST_DIR")) |
| [`src/ceiling_tests.rs`](src/ceiling_tests.rs) | the image ceiling, including the committed `image_capability_ceiling.bin` ([`ceiling_tests.rs:9`](src/ceiling_tests.rs#L9 "COMMITTED")) |

## What it proves

| Test | Property |
|---|---|
| `a_release_build_refuses_each_override_and_names_only_those_set` | every choice of overrides is refused in a release build, naming those set alone ([`userland/baked_trust_proofs/src/refusal_tests.rs:27`](src/refusal_tests.rs#L27 "a_release_build_refuses_each_override_and_names_only_those_set")) |
| `a_release_build_with_the_trees_trust_goes_on` | the trust of the tree passes |
| `a_build_that_is_not_for_release_may_take_a_test_set` | any other build may take each ([`userland/baked_trust_proofs/src/refusal_tests.rs:42`](src/refusal_tests.rs#L42 "a_build_that_is_not_for_release_may_take_a_test_set")) |
| `the_build_asks_before_it_reads_the_set` | the refusal is decided before the set is read |
| `the_build_refuses_records_the_parser_refuses` | records the bundle parser refuses fail the build ([`userland/baked_trust_proofs/src/refusal_tests.rs:79`](src/refusal_tests.rs#L79 "the_build_refuses_records_the_parser_refuses")) |
| `the_build_refuses_before_it_reads_the_records` | the refusal is decided before the records are read ([`userland/baked_trust_proofs/src/refusal_tests.rs:71`](src/refusal_tests.rs#L71 "the_build_refuses_before_it_reads_the_records")) |
| `a_named_ceiling_is_read_in_place_of_the_sealed_one_and_held_strict` | a ceiling named at build time takes the place of the sealed one and may be neither absent, short nor zero |
| `a_strict_build_refuses_an_absent_ceiling`, `..._of_any_other_length`, `..._a_zero_ceiling` | absent, wrong-length or zero ceilings are refused ([`ceiling_tests.rs:27`](src/ceiling_tests.rs#L27 "a_strict_build_refuses_a_zero_ceiling")) |
| `a_strict_build_takes_any_non_zero_eight_byte_ceiling` | any non-zero 8-byte ceiling is taken |
| `a_development_build_refuses_nothing` | development builds keep the unrestricted default ([`ceiling_tests.rs:40`](src/ceiling_tests.rs#L40 "a_development_build_refuses_nothing")) |
| `the_committed_ceiling_builds_strict` | the committed ceiling passes the strict rule ([`ceiling_tests.rs:47`](src/ceiling_tests.rs#L47 "the_committed_ceiling_builds_strict")) |

## Run it

```sh
cargo test --manifest-path userland/baked_trust_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-baked_trust_proofs -L
```

Run here on 2026-12-24 with `--offline`: 35 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- It tests the decision of the build rules, not a built kernel; the rules are mounted by the build files [`build_baked_trust.rs:24`](../../build_baked_trust.rs#L24 "build_baked_trust_rule") and [`build_trust_stage.rs`](../../build_trust_stage.rs#L23 "build_ceiling_rule").
- It does not check the contents of the trust set, only which set a release may take.
