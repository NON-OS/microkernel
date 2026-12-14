# ADR 0003, plan: the tests, the two-machine run, and the code changes by file

**Status:** accepted, 2026-12-14 (proposed 2026-12-11). Part of [ADR 0003](0003-publish-time-quote.md). Nothing on this page is built. A file that exists is a link. A file named without a link, by its name and the directory it would go in, does not exist yet.

## Order of the work

Each unit is one commit with its own tests. Units 1 to 5 are on the trust path and none of them lands before this record is accepted; unit 1 is not an exception, although nothing calls it. Three rules of order:

- **No commit of the tree passes a publish document without the two comparisons.** Today the gate refuses every receipt of another machine at step 7 ([`userland/nonos_receipt_check/src/steps/quote.rs:36-39`](../userland/nonos_receipt_check/src/steps/quote.rs#L36-L39 "parse")), and the release check hands the gate the receipt and the measurement alone ([`userland/nonos_dev_release_check/src/check.rs:67`](../userland/nonos_dev_release_check/src/check.rs#L67 "admit")). If step 7 learned the publish path alone, a document made in software would pass with no comparison of the trailer against link 5 and none of `app_key` against the publisher key. So the publish path of step 7, `ReceiptOtherTrailer` and `ReceiptOtherPublisher` are one commit, unit 4.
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

## The two-machine booted run (proposed; not run)

No guest was booted for this record: it changes no code. The run below is what the units above must pass before any of this is called working. It needs unit 6.

**Set-up.** One development image ([`tools/nonos_dev_image/README.md`](../tools/nonos_dev_image/README.md)). Two guests, A and B, each started with `tools/nonos-qemu --image IMG --tpm --headless` from a target directory of its own, so that each has its own software TPM state and data disk. How the listing and the three files reach B is the choice of unit 6; the run needs only that B holds them.

| Step | On | Action | Expected |
|---|---|---|---|
| 1 | A | `nonos dev new`, `build`, `publish` of one app; consent on the strip | the strip line ends "with a quote of this machine"; the Terminal prints that the app ran and was quoted; `out/NAME.receipt` holds a `NONOSPUB` link 7 |
| 2 | host | `nonos-verify` on the receipt taken from A | seven steps pass, kind 4, the note "quoted at publish, key not certified", `pcr9` equal to the value the loader of A logged |
| 3 | B | install the app from the listing | the release check passes; the strip shows the name, release 1, the capabilities and the root; after consent the app starts in the release form and its window opens |
| 4 | B | the same with one byte changed, in turn, in the package, the trailer, the receipt outside link 7, and link 7 | refused at checks 3, 4, 5 and 5 of the verifier page; nothing is shown on the strip |
| 5 | B | the same with a receipt whose link 7 was changed and the listing signed again with the developer key of A | refused at step 7 with `Binding`, `Signature` or `PcrDigest` by the byte changed |
| 6 | B | a listing of the files of A signed by the developer key of another app | `ReceiptOtherPublisher` |
| 7 | A | `nonos dev publish` of an app whose program was changed after the build | the local start is refused and nothing is quoted |
| 8 | A | operation 16 from a test capsule that is not the keyring | `EPERM` |
| 8a | A | a second Terminal asks operation 64 for three app names and then operation 65, with nobody at the strip | three answers of 32 bytes; operation 65 answers `EACCES`; no document is in the memory or the files of that Terminal |
| 8b | A | `nonos dev publish`, and the person refuses on the strip | no listing, `out/NAME.receipt` keeps an empty link 7, operation 65 answers `EACCES` |
| 8c | a release image | `nonos dev publish` | refused at the local start; operation 16 called from a test build of the keyring answers `EPERM` or `EINVAL`, never a document |
| 9 | A | publish two apps; compare the two documents on the host | the two `ak_public` differ and neither is the machine key of A |
| 10 | A | reboot, publish release 2 of the first app | `ak_public` equals that of release 1 |
| 11 | A, no TPM | start without `--tpm`, publish | the Terminal says the app is listed for this machine only; link 7 is empty |

The line for the report of the unit that lands the code, with COMMIT the commit of unit 6: `GUEST JOB: COMMIT, two guests from one development image each with --tpm, steps 1 to 11 with 8a to 8c of adr/0003-publish-time-quote-plan.md, every Expected cell observed on the serial log or the screen`.

## The code changes, by file (proposed)

**Kernel.**

| File | Change |
|---|---|
| `publish_template.rs`, new in `src/security/tpm/ak/` | the template of the publish key with the unique field |
| `publish_key.rs`, new in the same directory | create under the owner hierarchy with the authorisation of [`machine_key/primary.rs`](../src/security/tpm/machine_key/primary.rs), parse the handle and the point, flush |
| [`src/security/attest_doc/produce_judge.rs`](../src/security/attest_doc/produce_judge.rs), [`produce_quote.rs`](../src/security/attest_doc/produce_quote.rs) | take the PCR list as a parameter; the machine path passes its eight |
| `publish_binding.rs`, new in `src/security/attest_doc/` | `Q`, with the context string; mounted by path in `nsh_attest` as the machine binding is ([`userland/nsh_attest/src/steps/mod.rs:20-29`](../userland/nsh_attest/src/steps/mod.rs#L20-L29 "binding")) |
| `publish_document.rs` and `publish_produce.rs`, new in the same directory | the encoder, and key, quote, judge, flush in one function |
| `admitted.rs`, new in `src/security/local_build/` | the table of local admissions of the boot |
| `publish_rule.rs`, new in the same directory | the thirteen checks as a pure rule over the copies, the build shape among them |
| [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs) | record the admission after a start that succeeded |
| [`src/syscall/microkernel/workbench_consent/ops.rs`](../src/syscall/microkernel/workbench_consent/ops.rs), a new `quote.rs` beside it | operation 16 under `nonos-dev-attest`, its caller, the refusal of a holder of Network, one copy in of each of the three inputs, the copy out |
| [`src/syscall/microkernel/workbench_consent/publish.rs`](../src/syscall/microkernel/workbench_consent/publish.rs), [`src/security/workbench/ask/widening.rs`](../src/security/workbench/ask/widening.rs), [`describe.rs`](../src/security/workbench/ask/describe.rs) | the publish ask record gains one byte, `Publish` gains the flag, the strip line gains its last words |
| `Cargo.toml` | the kernel depends on `nonos_receipt` to frame the receipt, write the build shape and run the chain; one userland crate, `nonos_pkg_drive`, is a kernel dependency already |

**Userland.**

| File | Change |
|---|---|
| a new directory `userland/nsh_attest/src/publish/` | constants, parser, check, the signer name; `lib.rs` exports them |
| `build_shape.rs` and `quoted.rs`, new in `userland/nonos_receipt/src/` | the writer of the receipt of a build from its four values; fill and empty link 7 |
| [`userland/nonos_receipt_check/src/steps/quote.rs`](../userland/nonos_receipt_check/src/steps/quote.rs), a new `quote_publish.rs` beside it | choose by the magic; the publish path with the shape and the signer name (unit 4, with the release check rows below) |
| [`userland/nonos_receipt_check/src/report.rs`](../userland/nonos_receipt_check/src/report.rs), [`gate.rs`](../userland/nonos_receipt_check/src/gate.rs) | the note; `Admitted` gains two fields |
| [`userland/nonos_dev_release_check/src/check.rs`](../userland/nonos_dev_release_check/src/check.rs), [`release.rs`](../userland/nonos_dev_release_check/src/release.rs), [`refused.rs`](../userland/nonos_dev_release_check/src/refused.rs), [`say.rs`](../userland/nonos_dev_release_check/src/say.rs) | the publisher key in `Release`, two refusals, two sentences |
| [`userland/nonos_dev/src/receipt.rs`](../userland/nonos_dev/src/receipt.rs) | call the writer in `nonos_receipt` |
| [`userland/nonos_devkey/src/wire.rs`](../userland/nonos_devkey/src/wire.rs), [`client.rs`](../userland/nonos_devkey/src/client.rs) | `OP_DEV_QUOTE` = 64, `OP_DEV_QUOTED` = 65 |
| `quote.rs` and `kept.rs`, new in `userland/capsule_keyring/src/devkey/`, and [`handle.rs`](../userland/capsule_keyring/src/devkey/handle.rs), [`flow.rs`](../userland/capsule_keyring/src/devkey/flow.rs), [`consent.rs`](../userland/capsule_keyring/src/devkey/consent.rs) | derive the public key, call operation 16, fill link 7, keep the receipt and answer with its hash; bind a proposal to the kept hash and set the byte of the ask; mark the receipt on approval, hand it out once, wipe it otherwise. The keyring gains `nonos_receipt` as a dependency of its `dev-publish` feature |
| [`userland/libc/src/workbench_consent.rs`](../userland/libc/src/workbench_consent.rs) | the wrapper of operation 16 |
| [`userland/capsule_terminal/src/command/builtin/dev/publish.rs`](../userland/capsule_terminal/src/command/builtin/dev/publish.rs), [`publish_job.rs`](../userland/capsule_terminal/src/command/builtin/dev/publish_job.rs), [`publish_read.rs`](../userland/capsule_terminal/src/command/builtin/dev/publish_read.rs) | the run, the request, the listing over the hash, the take after the approval, the check, the sentences |
| [`nonos-verify/src/receipt.rs`](../nonos-verify/src/receipt.rs) | print the note and the PCR values |

**ABI and pages.**

| File | Change |
|---|---|
| `abi/receipt_chain.md`, `abi/receipt_chain.toml` | link 7 holds a machine document of version 6 or a publish document of version 1; the table of the publish document. This moves the hash `tests/frozen.rs` of `nonos_receipt` pins (open question 6 of the main page) |
| `docs/reference/syscalls-mk-q-z.md` and the page of the consent call | operation 16 |
| `docs/using/build-an-app.md`, `docs/using/marketplace.md` | what publish does now, and what "quoted at publish, key not certified" means |
| `userland/nonos_receipt_check/README.md`, `userland/nonos_dev_release_check/README.md` | the publish path, the new checks; the "Open" section of the second, which still says a build writes no receipt, is brought up to date |
| `tools/nix/inputs.json`, `fuzz/targets.json` | regenerated for the new files |

## What the tests cannot show

- **That a hardware TPM behaves as the software TPM.** The obfuscation of the counters and the derivation from the unique field are tested on the reference code. A run on one hardware TPM of each maker in the hardware matrix is needed before the privacy page is relied on; it is not planned here.
- **That a quote came from a TPM.** No test can, by design: no certificate names the publish key (the main page, "What machine B can and cannot conclude"). The signer name shows what the key claims to be, not where it lives.
- **That the tree hash and the recipe digest are true.** The kernel never sees the sources; the quote covers the two values and proves nothing about them.
- **That the clock does not link apps.** It does, in the cases of limit 3 of the privacy page; `publish_counters` records it so that a later change is seen.
- **Anything on a booted machine**, until the two-machine run above has been made on the commit that lands unit 6.
