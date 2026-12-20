# ADR 0003, plan: the order of the work and the tests

Part of the [plan](0003-publish-time-quote-plan.md) of ADR 0003: the units in
the order they land, the host model tests, the tests on a software TPM, and
the fuzzing. Nothing on this page is built.

## Order of the work

Each unit is one commit with its own tests. Units 1 to 5 are on the trust path and none of them lands before this record is accepted; unit 1 is not an exception, although nothing calls it. Three rules of order:

- **No commit of the tree passes a publish document without the two comparisons.** Today the gate refuses every receipt of another machine at step 7 ([`userland/nonos_receipt_check/src/steps/quote.rs:44-47`](../userland/nonos_receipt_check/src/steps/quote.rs#L44-L47 "parse")), and the release check hands the gate the receipt and the measurement alone ([`userland/nonos_dev_release_check/src/check.rs:68`](../userland/nonos_dev_release_check/src/check.rs#L68 "admit")). If step 7 learned the publish path alone, a document made in software would pass with no comparison of the trailer against link 5 and none of `app_key` against the publisher key. So the publish path of step 7, `ReceiptOtherTrailer` and `ReceiptOtherPublisher` are one commit, unit 4.
- **Unit 1 changes no check.** It adds the parser and the check to `nsh_attest` as functions with no caller outside their tests. Step 7 still fails at `document` for every publish document after it.
- **The store wiring comes after unit 4.** Unit 6 gives the release check its first caller; it depends on unit 4 and may not land before it.

| Unit | What lands | Depends on |
|---|---|---|
| 1 | the reader as a library: the `NONOSPUB` parser, the check with the signer name, the builders and host tests in `nsh_attest`; the writer of the build shape and `quoted` in `nonos_receipt` | the acceptance of this record |
| 2 | the kernel TPM side: the publish key template, create, quote and flush, the judge taking a PCR list | the acceptance; the TPM tests on a software TPM |
| 3 | the kernel rule, under `nonos-dev-attest` alone: the table of local admissions, operation 16 with its thirteen checks, the byte in the publish ask and its strip words | units 1 and 2 |
| 4 | step 7 chooses by the magic and gains the publish path, and in the same commit the release check gains `ReceiptOtherTrailer` and `ReceiptOtherPublisher` | unit 1 |
| 5 | the keyring operations 64 and 65 with the kept receipt, and the Terminal steps of `nonos dev publish` | units 3 and 4 |
| 6 | the store calls the release check, asks for the enrol and starts the app in the release form through a new wrapper in `userland/libc` | outside this record; unit 4; needed for the two-machine run |
| 7 | the ABI pages and the user pages | units 1 to 5 |

## Host model tests (proposed)

Host tests run the shipped source by path on the build machine. They are predictions of what a booted machine does, not a booted run.

| Crate | Test | What it holds |
|---|---|---|
| `userland/nsh_attest_proofs` | a builder `publish.rs` in `src/build/`, and `publish_parse.rs` in `src/tests/` | a document built with the scratch keys of the crate parses; every cut, every length over its limit, a trailing byte, another magic and another version are refused with the reason of the [verifier page](0003-publish-time-quote-verifier.md) |
| | `publish_binding.rs` | `Q` changes with each input and with the context; a `TPMS_ATTEST` made under `nonos.attest.bind.v4` is refused as `Binding`; a machine document is refused by the publish parser and a publish document by the machine parser |
| | `publish_quote.rs` | the selection must be exactly PCR 8 and 9; a changed `pcr8` or `pcr9` is `PcrDigest`; a signature under another key is `Signature` |
| | `publish_signer.rs` | the qualified signer must be the name computed from the publish template and `ak_public` under the owner hierarchy: a structure whose signer is the machine key name, a key with other attributes, or a key of another hierarchy is `Signer`, each with a signature that verifies |
| | `publish_one_byte.rs` | each byte of a document changed in turn is refused, except the second valid `s` and a padded `r` or `s`, which the test names and counts |
| `userland/nonos_receipt` | `build_shape.rs` and `quoted.rs` in `tests/` | the writer gives byte for byte what `nonos dev build` writes today; `quoted` keeps L6 and every byte of links 1 to 6, changes L7, and refuses a document over 1312 bytes; emptying link 7 gives back the build receipt |
| `userland/nonos_receipt_check` | `publish.rs` in `tests/` | a build receipt with a publish document passes all seven steps with the note `QuotedAtPublish`; kind 1, 2 and 3 with a publish document fail at `kind`; a receipt with a sealed test count, a theorem count, an outcome, an inference record or another origin fails at `shape`, each with a document quoted over its own L6; another head fails at `challenge` |
| | change to [`tests/one_byte.rs`](../userland/nonos_receipt_check/tests/one_byte.rs) | the existing sweep, run over a receipt with a publish document: every changed byte fails at the step that reads it or at the chain |
| | change to [`tests/gate.rs`](../userland/nonos_receipt_check/tests/gate.rs) | `Admitted` carries the trailer digest and the developer key |
| `userland/nonos_dev_release_check` | change to [`tests/refused.rs`](../userland/nonos_dev_release_check/tests/refused.rs), [`tests/passes.rs`](../userland/nonos_dev_release_check/tests/passes.rs), [`tests/say.rs`](../userland/nonos_dev_release_check/tests/say.rs) | a release with a publish document passes; a trailer that folds but is not the one of link 5 is `ReceiptOtherTrailer`; a listing under another publisher key and a machine document are `ReceiptOtherPublisher`; each has its sentence. A document made with a software key over a receipt whose trailer or publisher differs is refused, which is the case that must never pass at any commit |
| `userland/nonos_dev` | change to [`tests/receipt.rs`](../userland/nonos_dev/tests/receipt.rs) | the receipt of a build is unchanged, byte for byte, now that the writer is in `nonos_receipt` |
| `userland/nonos_devkey` | change to [`tests/framing.rs`](../userland/nonos_devkey/tests/framing.rs) | the frames of `OP_DEV_QUOTE` and `OP_DEV_QUOTED`, their limits, and that 64 and 65 are not among the four numbers in use |
| `userland/devkey_proofs` | new tests | the keyring serves both operations to a Terminal alone and derives the developer key from the app name of the request; operation 64 answers with 32 bytes and never with a document; operation 65 answers `EACCES` before the approval, after a refusal, after a withdrawal, after the ask went stale, for another asker and on a second take, and gives the receipt once after the approval; a proposal whose anchor 3 is not the kept hash wipes the kept receipt and is asked without the quote byte |
| `userland/kernel_proofs` | `consent_quote_tests.rs` in `src/workbench_rule/` | operation 16 is 16, its caller is `keyring`, the owner check comes before any read, as [`consent_enrol_tests.rs`](../userland/kernel_proofs/src/workbench_rule/consent_enrol_tests.rs) holds for operations 10 to 14 |
| | `publish_tests.rs` in `security/local_build_rules/` | the thirteen checks as a pure rule: each refusal, and the order (a holder of Network refused before any read, the ceiling before the receipt is read, the shape before the fold, the fold before the admission table, the pace before the TPM); a receipt that differs from the build shape in any one byte of links 1 to 6 other than the four free values is refused |
| | `publish_copy_tests.rs` in the same directory | the handler reads the record, the receipt and the trailer once each: with a source that gives other bytes on a second read, the head quoted is the head of the first bytes, and the count of reads is three |
| | the same `consent_quote_tests.rs` | without `nonos-dev-attest` the handler has no arm for 16 |
| | `admitted_tests.rs` in the same directory | the table: an entry after a start, none after a refused start, the capabilities of the tag and not the sum with console grants, exact comparison, 64 entries with the oldest dropped |
| | change to [`attest_pace/tests.rs`](../userland/kernel_proofs/src/attest_pace/tests.rs) | machine documents and publish quotes draw on one bucket |
| `userland/tpm_enroll_proofs` | `publish_tests.rs` in `security/attest_doc/`, change to [`judge_tests.rs`](../userland/tpm_enroll_proofs/src/security/attest_doc/judge_tests.rs) | the kernel encoder writes the bytes the `nsh_attest` parser reads; the judge with the list 8, 9; the kernel computes L6 from the receipt and never takes it from the caller |
| `nonos-verify` | change to [`src/receipt_tests.rs`](../nonos-verify/src/receipt_tests.rs) | the host tool prints the note and both PCR values |

## Tests on a software TPM (proposed)

These hold the statements the design takes from the TPM specification. They go beside the live quote tests that exist ([`userland/tpm_enroll_proofs/src/security/tpm/live/quote_tests.rs`](../userland/tpm_enroll_proofs/src/security/tpm/live/quote_tests.rs), [`owner_state_tests.rs`](../userland/tpm_enroll_proofs/src/security/tpm/live/owner_state_tests.rs)) and run where `swtpm` is installed; CI fails on a skipped live test (`userland/tpm_enroll_proofs/README.md`, lines 34 to 36).

| Test | What it holds |
|---|---|
| `publish_key_same` | one developer key gives one public point, before and after the software TPM is restarted |
| `publish_key_apart` | two developer keys give two points, and neither is the machine key |
| `publish_key_cleared` | after `TPM2_Clear` the same developer key gives another point |
| `publish_key_restricted` | the key signs a quote; the TPM refuses `TPM2_Sign` of a digest given without a ticket, and of a digest whose hashed bytes begin with the generated magic; it does sign a digest of other bytes with a ticket of `TPM2_Hash`, which is why the kernel sends no `TPM2_Sign` on the handle |
| `publish_signer_name` | the qualified signer in a quote made by the kernel code equals the name the verifier computes from the template, the public point and the owner hierarchy; under the machine key it does not |
| `publish_quote_checks` | a quote over PCR 8 and 9 made by the kernel code passes `check_quote` of `nsh_attest` with the list 8, 9 |
| `publish_counters` | in one power cycle, `resetCount`, `restartCount` and `firmwareVersion` differ between two publish keys and from the values under the machine key; `clock` does not (the stated limit 3 of the [privacy page](0003-publish-time-quote-privacy.md)); under one publish key, a reset of the software TPM between two quotes moves `resetCount` by exactly one (the stated limit 1) |
| `publish_owner_sealed` | the key is made with the owner under its policy as well as under the empty password |
| `publish_flushed` | after 16 quotes in a row no transient handle is left, and after a quote that fails none is left |

A software TPM is the reference code. A hardware TPM may differ in what it obfuscates; the booted run on hardware is not part of this plan and is named under "What the tests cannot show".

## Fuzzing (proposed)

One target, `attest_publish`, in `userland/nsh_attest_proofs/fuzz` beside `attest_doc` and `attest_quote`, listed in `fuzz/targets.json` under `ci`: arbitrary bytes to the publish parser and check never panic, and whatever passes was signed by the key it carries.
