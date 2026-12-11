# nonos-harden: the verdict, its signature and its proofs

The second half of [nonos-harden.md](nonos-harden.md), which says what the command checks and what GO means.

## The verdict format, `nonos-harden-verdict/1`

`--format json` prints the verdict as one JSON object, and `--out` writes it
the same way. If the meaning of any field changes, the format gets a new
number. It is never changed silently.

| field | meaning |
|---|---|
| `format` | always `"nonos-harden-verdict/1"` |
| `tool` | `"nonos-harden <version>"` |
| `overall` | `"go"` or `"no-go"` |
| `verdict` | the one line: `GO` or `GO (development image, not a release)`, followed by `, N declared limit(s)` when checks carry limits; or `NO-GO: …` |
| `kind` | `"release"`, `"development"` or `"unknown"` |
| `limits` | how many limits the checks carry, in all |
| `release` | the release directory, as an absolute path |
| `record_sha256` | the SHA-256 of `nonos-release.json`, or `null` if it was not read |
| `tree` | the tree checked against, as an absolute path, or `null` |
| `tree_head` | the HEAD commit of the tree, or `null` |
| `signer` | the Ed25519 public key of the operator in hex when the verdict is signed, else `null` |
| `scope` | what the verdict covers (host checks only; nothing booted) |
| `checks` | one object per check, in run order: `id`, `status` (`pass`, `fail`, `not-run`), `reason`, and `limits` (only when there are any) |

The text form holds the same facts, in this order:

1. one line per check
2. the verdict line
3. one `  limit: <check>: does not cover <what>` line per limit

Control characters and bidirectional marks in any reason are replaced with
U+FFFD, so a hostile file name cannot rewrite your terminal.

## Signing

```
nonos-harden check --release out/ --out verdict.json --format json --sign-key ~/my.key
nonos-harden verify-signature --verdict verdict.json --signature verdict.json.sig --public-key <hex>
```

- **Key forms.** `--sign-key` takes your Ed25519 key in one of three forms: a
  32-byte seed file, 64 hex digits, or a nonos-sign `NONOSSK1` seed file. The
  key is read and vetted **before** any check runs. It is read once, at most
  4 KiB of it, and the bytes read are cleared.
- **Refused keys.** The key is refused if it lies under `nonos-data/` or
  `nonos-bootloader/keys/`, or in the `.keys/` directory of a NONOS checkout.
  Links are followed first. It is also refused if its public key is any
  Ed25519 key published in `nonos-data/trust/keys/` of the tree, whether in a
  NONOSPK1 file or raw, as the kernel key is kept. Each published key file is
  read bounded and without following a link.
- **The signature file.** The signature (64 bytes, hex) is written to
  `FILE.sig` and covers the exact bytes of `FILE`. The verdict names the
  signer.
- **How files are written.** Each file is written into a new file created
  beside it under an unpredictable name, then renamed into place. Nothing is
  ever written through a name or link someone planted there.
- **If writing fails.** If the verdict or the signature cannot be written,
  nothing is delivered. No unsigned file is left behind, and the exit status
  is 3.
- **Verifying.** `verify-signature` checks the signature with strict
  verification. It also checks that the verdict names the given key as its
  signer.

## Exit status

| code | meaning |
|---|---|
| 0 | GO over a release (for `verify-signature`: the signature verifies) |
| 1 | NO-GO |
| 2 | bad command line, a signing key refused, or a tree inside the release |
| 3 | the verdict could not be written or signed |
| 4 | the signature does not verify |
| 5 | GO over a development image: every check passed, but it is not a release |

The command line is read strictly. It refuses unknown, repeated or empty
flags, and it refuses `--sign-key` without `--out`.

## How it is proved

Run the proofs with `cargo test --manifest-path nonos-harden/Cargo.toml`.
They are in the test lanes of the tree.

- **Fixtures.** The proofs build a sealed release with the code the seal itself runs.
  `sign-kernel` makes the signature block and footer, and `embed-trailer`
  assembles the attested kernel, inside a real git tree that has its own
  keys.
- **GO cases.** That development release reads
  `GO (development image, not a release), 1 declared limit` and exits 5. The
  release profile reads `GO, 1 declared limit` and exits 0.
- **One flipped byte.** The `tools/nonos-flip-byte` in the tree itself flips one byte
  in a copy of the release, and the copy reads NO-GO:
  - A byte flipped in the image names `release.sealed`.
  - A byte flipped in the kernel names both `release.sealed` and
    `release.kernel-signature`.
- **The attacks of the adversarial review.** Each attack from the review is a
  proof, and each now fails as it should:
  - an unsigned kernel on the ESP;
  - kernel bytes changed after the record was written;
  - other kernel keys in a release tree;
  - a tree planted inside the release;
  - a file git ignores;
  - a rename into the trust set;
  - a skip-worktree flag;
  - a clean filter;
  - a changed executable bit;
  - a link in place of a tracked file;
  - a link planted beside the verdict;
  - a FIFO, a link or an oversized file where a file is read;
  - a grandchild process past the time limit.
- **Fuzzing (proptest).** Every parser of untrusted input gets arbitrary
  bytes and also mutated or cut copies of the genuine documents. The parsers
  covered are the record, the receipt, the ledger, the kernel image, the
  verifier report, the matrix summary, the key file, and the declared-limits
  list.
  - No parser panics.
  - A mutated record that is still accepted names only safe paths and
    well-formed digests.
  - No mutation of the kernel is accepted as another kernel or another
    rollback index.
  - Every cut of the kernel is refused.
- **Mutants.** Each line of `nonos-harden/mutants.json` breaks one rule and
  names the proof that catches it. `python3 nonos-harden/mutants.py` applies
  each mutant to a copy of the crate and checks that its proof fails. The crate
  itself is never changed. A separate proof checks that every mutant still
  applies exactly once.

### Mutant results

`python3 nonos-harden/mutants.py` was run on the crate as it lands. All 55 mutants are caught, and none escaped.

| mutant | file | caught by |
|---|---|---|
| `plan-skips-kernel-signature` | `nonos-harden/src/plan.rs` | `plan_tests::every_check_runs_in_order_every_time` |
| `plan-skips-sealed` | `nonos-harden/src/plan.rs` | `plan_tests::every_check_runs_in_order_every_time` |
| `plan-skips-proof-crates` | `nonos-harden/src/plan.rs` | `plan_tests::every_check_runs_in_order_every_time` |
| `decide-not-run-counts-as-pass` | `nonos-harden/src/verdict/decide.rs` | `verdict_tests::go_needs_every_check_run_and_passed_and_the_kind_known` |
| `decide-unknown-kind-is-go` | `nonos-harden/src/verdict/decide.rs` | `verdict_tests::go_needs_every_check_run_and_passed_and_the_kind_known` |
| `decide-no-checks-is-not-refused` | `nonos-harden/src/verdict/decide.rs` | `verdict_tests::go_needs_every_check_run_and_passed_and_the_kind_known` |
| `decide-dev-reads-plain-go` | `nonos-harden/src/verdict/decide.rs` | `plan_go_tests::a_passing_development_release_reads_go_not_a_release_and_a_release_go` |
| `deliver-dev-go-exits-0` | `nonos-harden/src/deliver.rs` | `plan_go_tests::a_passing_development_release_reads_go_not_a_release_and_a_release_go` |
| `judge-ignores-failed-checks` | `nonos-harden/src/tree/judge.rs` | `judge_tests::a_failed_check_or_one_of_unknown_status_fails` |
| `judge-ignores-gaps` | `nonos-harden/src/tree/judge.rs` | `judge_tests::a_check_that_could_not_run_does_not_pass_though_the_tool_exits_0` |
| `judge-ignores-exit-code` | `nonos-harden/src/tree/judge.rs` | `judge_more_tests::no_report_an_empty_one_or_a_bad_exit_does_not_pass` |
| `sealed-accepts-any-digest` | `nonos-harden/src/release/sealed.rs` | `sealed_tests::one_flipped_byte_anywhere_fails_and_is_named` |
| `sealed-dir-allows-extra-files` | `nonos-harden/src/release/sealed_dir.rs` | `sealed_tests::a_file_missing_from_the_esp_or_one_added_to_it_fails` |
| `resolve-follows-symlinks` | `nonos-harden/src/release/resolve.rs` | `sealed_link_tests::a_link_in_place_of_a_sealed_file_fails_even_to_the_same_bytes` |
| `kind-allows-dev-attest-release` | `nonos-harden/src/release/kind.rs` | `kind_tests::a_release_profile_carrying_the_development_attestation_is_no_go` |
| `kernel-ed25519-not-checked` | `nonos-harden/src/release/kernel_keys.rs` | `kernel_tests::a_changed_byte_of_either_signature_alone_is_caught` |
| `kernel-mldsa-not-checked` | `nonos-harden/src/release/kernel_keys.rs` | `kernel_tests::a_changed_byte_of_either_signature_alone_is_caught` |
| `kernel-rollback-not-compared` | `nonos-harden/src/release/kernel_check.rs` | `kernel_key_tests::a_rollback_index_the_record_does_not_name_is_refused` |
| `source-allows-changes-outside-staging` | `nonos-harden/src/tree/source.rs` | `source_tests::a_change_or_an_addition_outside_the_trust_set_fails_and_is_named` |
| `source-allows-commit-not-in-history` | `nonos-harden/src/tree/source.rs` | `source_fail_tests::a_commit_the_tree_lacks_or_a_head_before_it_fails` |
| `ledger-allows-unlisted-files` | `nonos-harden/src/tree/ledger.rs` | `ledger_tests::a_changed_missing_or_added_file_fails_and_is_named` |
| `receipt-allows-unsealed-artifact` | `nonos-harden/src/release/receipt_agree.rs` | `receipt_tests::a_receipt_that_disagrees_with_the_release_fails` |
| `receipt-drops-limits` | `nonos-harden/src/release/receipt_check.rs` | `receipt_shape_tests::a_dirty_sealing_tree_is_stated_as_a_limit_and_not_hidden` |
| `matrix-ignores-failed-steps` | `nonos-harden/src/tree/summary.rs` | `matrix_tests::a_row_whose_steps_pass_passes_and_one_that_fails_is_named` |
| `inputs-ignores-exit-code` | `nonos-harden/src/tree/inputs.rs` | `matrix_tests::the_build_inputs_pass_only_when_inputs_py_does` |
| `sign-key-place-not-refused` | `nonos-harden/src/sign/refuse.rs` | `sign_refuse_tests::a_key_where_nonos_keeps_its_keys_is_refused_before_any_check_runs` |
| `sign-nonos-public-key-not-refused` | `nonos-harden/src/sign/refuse.rs` | `sign_refuse_more_tests::a_key_the_trust_set_publishes_is_refused` |
| `verify-signature-ignores-named-signer` | `nonos-harden/src/sign/verify.rs` | `sign_tamper_tests::a_verdict_naming_another_signer_does_not_verify_though_signed` |
| `deliver-leaves-unsigned-verdict` | `nonos-harden/src/deliver.rs` | `sign_tamper_tests::a_signature_that_cannot_be_written_leaves_no_unsigned_verdict` |
| `cli-allows-repeated-flag` | `nonos-harden/src/cli/flags.rs` | `cli_tests::anything_else_is_refused` |
| `clean-passes-control-characters` | `nonos-harden/src/verdict/text.rs` | `verdict_tests::the_text_verdict_cannot_be_steered_by_what_it_quotes` |
| `path-allows-dot-dot` | `nonos-harden/src/release/path.rs` | `record_tests::a_path_that_could_leave_the_release_is_refused` |
| `judge-accepts-undeclared-gap` | `nonos-harden/src/tree/judge.rs` | `declared_tests::a_gap_the_tree_does_not_declare_is_no_go` |
| `judge-gap-declared-for-any-module` | `nonos-harden/src/tree/judge.rs` | `declared_tests::a_gap_declared_for_one_module_is_undeclared_for_another` |
| `verify-missing-list-reads-as-empty` | `nonos-harden/src/tree/verify.rs` | `declared_tests::without_a_declared_list_in_its_format_no_verifier_passes` |
| `decide-go-line-hides-one-limit` | `nonos-harden/src/verdict/decide.rs` | `limits_tests::what_the_unsigned_record_alone_holds_is_a_limit_on_every_go` |
| `decide-go-line-hides-many-limits` | `nonos-harden/src/verdict/decide.rs` | `limits_tests::a_go_over_a_declared_gap_counts_and_lists_it_under_the_verdict` |
| `text-does-not-list-limits` | `nonos-harden/src/verdict/text.rs` | `limits_tests::a_go_over_a_declared_gap_counts_and_lists_it_under_the_verdict` |
| `kernel-verified-bytes-not-bound` | `nonos-harden/src/release/kernel_bind.rs` | `kernel_bind_tests::a_kernel_changed_after_the_record_was_written_fails` |
| `kernel-esp-copy-not-bound` | `nonos-harden/src/release/kernel_bind.rs` | `kernel_bind_tests::an_esp_kernel_other_than_the_signed_one_fails_though_the_record_agrees` |
| `kernel-rollback-optional` | `nonos-harden/src/release/kernel_check.rs` | `kernel_bind_tests::a_record_without_an_esp_kernel_or_a_rollback_index_fails` |
| `footer-reserved-bytes-unchecked` | `nonos-harden/src/release/kernel.rs` | `kernel_footer_tests::reserved_footer_bytes_not_as_embed_trailer_writes_them_are_refused` |
| `source-blob-hash-ignored` | `nonos-harden/src/tree/blob_same.rs` | `source_tests::a_change_or_an_addition_outside_the_trust_set_fails_and_is_named` |
| `source-exec-bit-ignored` | `nonos-harden/src/tree/blob_same.rs` | `source_hide_tests::a_changed_executable_bit_or_a_link_in_place_of_a_file_is_a_change` |
| `source-untracked-files-ignored` | `nonos-harden/src/tree/untracked.rs` | `source_hide_tests::a_file_git_ignores_is_still_a_file_the_commit_does_not_hold` |
| `source-release-accepts-other-kernel-keys` | `nonos-harden/src/tree/source.rs` | `source_keys_tests::a_release_tree_with_other_kernel_keys_than_its_commit_fails` |
| `choose-allows-tree-inside-release` | `nonos-harden/src/tree/mod.rs` | `tree_choice_tests::a_tree_at_or_inside_the_release_is_refused` |
| `sealed-drops-unbound-limit` | `nonos-harden/src/release/sealed.rs` | `limits_tests::what_the_unsigned_record_alone_holds_is_a_limit_on_every_go` |
| `write-uses-a-predictable-partial-name` | `nonos-harden/src/write.rs` | `fs_tests::a_link_planted_beside_the_verdict_is_not_written_through` |
| `read-follows-a-final-link` | `nonos-harden/src/release/read.rs` | `fs_tests::a_fifo_a_link_or_an_oversized_file_is_refused_at_once` |
| `runner-kills-only-the-child` | `nonos-harden/src/tree/system.rs` | `runner_group_tests::a_process_the_verifier_started_is_stopped_with_it` |
| `runner-builds-in-the-trees-target` | `nonos-harden/src/tree/system.rs` | `runner_group_tests::cargo_and_python_write_into_the_runs_own_space` |
| `choose-keeps-a-relative-tree` | `nonos-harden/src/tree/mod.rs` | `boot_gate_tests::a_relative_release_and_tree_reach_every_verifier_as_absolute_paths` |
| `kernel-ed-key-any-length` | `nonos-harden/src/release/kernel_key_files.rs` | `kernel_key_tests::a_key_file_of_the_wrong_kind_is_refused` |
| `refusal-misses-the-raw-kernel-key` | `nonos-harden/src/sign/refuse.rs` | `boot_gate_tests::the_raw_kernel_key_cannot_sign_a_verdict` |
