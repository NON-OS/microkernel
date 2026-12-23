# exposure_proofs

Host proofs for U3, the exposure map: the `audit` command of the terminal,
which joins the kernel process table with the capsule registry and labels
what each capsule can reach, and the two checks of who holds `Admin` and
`Debug`, one on the About screen and one in the attest service
([`src/lib.rs:24`](src/lib.rs#L24 "attest_live")). The shipping source of
`capsule_terminal`, `capsule_about` and `capsule_attest` is mounted with
`#[path]` at the `crate::` paths it names, so the tests run that code. No
other crate depends on it. The user page is [audit](../../docs/using/audit.md).

## What it holds

| Path | Role |
|---|---|
| [`src/command/builtin/audit/mod.rs`](src/command/builtin/audit/mod.rs#L18 "agent") | the `audit` join, format and agent view, mounted from `capsule_terminal` |
| [`src/lib.rs:26`](src/lib.rs#L26 "path") | the About holder check `held_by.rs`, mounted from `capsule_about` |
| [`src/attest_live/mod.rs`](src/attest_live/mod.rs#L18 "caps") | the live capability state of `capsule_attest` |
| [`src/tests/model.rs`](src/tests/model.rs#L7 "kernel_bits") | the capability bits read from kernel source, and seeded masks |
| [`src/tests/mod.rs`](src/tests/mod.rs#L14 "format_tests") | the model, stated apart from the code: which bits reach network, storage and devices; Admin held by init alone; Debug never with input or secret bits |

## What it proves

| File | Property | Cite |
|---|---|---|
| `reach_tests.rs` | every reach verdict is the gate of the kernel, over every bit, every pair and seeded masks | [reach](src/tests/reach_tests.rs#L12 "every_verdict_is_the_kernels_gate") |
| `join_tests.rs` | every capsule in the process table or the registry is one row | [join](src/tests/join_tests.rs#L10 "every_capsule_in_either_list_is_one_row") |
| `holders_tests.rs` | the About and attest checks count what the model forbids, from one list of Admin holders | [holders](src/tests/holders_tests.rs#L23 "both_checks_count_what_the_model_forbids") |
| `names_tests.rs` | every named Admin holder is a name the kernel spawns | [names](src/tests/names_tests.rs#L8 "every_named_holder_is_spawned_and_every_claim_fits") |
| `names_unknown_tests.rs` | every set bit prints once, by name or as `unknown bit N` | [unknown](src/tests/names_unknown_tests.rs#L11 "no_bit_is_dropped_and_the_unknown_are_said") |
| `view_tests.rs` | the columns state verdicts; the agent view names the signer of the ceiling | [view](src/tests/view_tests.rs#L19 "each_column_says_its_verdict") |
| `withheld_tests.rs` | a capsule the spawn gate withheld `Debug` from says so | [withheld](src/tests/withheld_tests.rs#L18 "a_withheld_debug_is_said_beside_the_capsule") |
| `hang_tests.rs` | a row broken for a screen of any width loses no word and breaks none | [hang](src/tests/hang_tests.rs#L37 "a_right_is_never_broken_at_any_width") |
| `format_tests.rs` | `audit` accepts two forms and refuses every other with the usage | [format](src/tests/format_tests.rs#L8 "only_the_two_forms_are_accepted") |
| `fuzz_tests.rs` | hostile registries and process tables never panic or print control bytes | [fuzz](src/tests/fuzz_tests.rs#L18 "hostile_tables_never_panic_or_print_control_bytes") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/exposure_proofs/Cargo.toml
```

Run on 2026-12-14: 12 tests passed, 0 failed.

## Limits

The kernel gates themselves are not run here: the model restates them and
reads the bit values from kernel source. The tests do not boot the terminal
or read a live process table.
