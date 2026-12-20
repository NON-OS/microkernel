# ADR 0003, plan: the two-machine run and the code changes

Part of the [plan](0003-publish-time-quote-plan.md) of ADR 0003: the booted
run on two machines, the code changes by file, and what the tests cannot show.
Nothing on this page is built. A file that exists is a link. A file named
without a link, by its name and the directory it would go in, does not exist
yet.

## The two-machine booted run (proposed; not run)

No guest was booted for this record: it changes no code. The run below is what the units of the [order of the work](0003-publish-time-quote-plan-tests.md#order-of-the-work) must pass before any of this is called working. It needs unit 6.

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
| 11 | A, no TPM | start without `--tpm`, publish | the Terminal says there is no TPM and that nothing is listed |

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
