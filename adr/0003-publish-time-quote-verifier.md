# ADR 0003, verifier: what machine B checks, in which order, and why each attack fails

**Status:** accepted, 2026-12-14 (proposed 2026-12-11). Part of [ADR 0003](0003-publish-time-quote.md). A row or sentence marked "today" cites the line that does it; one marked "proposed" names code that does not exist.

## What machine B holds

Machine B holds the signed index, one release of it, and three files fetched by content hash: the package, the v5 trailer and the receipt. It holds nothing from machine A directly and asks machine A nothing. The publish document is inside the receipt.

One gap comes first. The release check has no caller: no manifest or source outside `userland/nonos_dev_release_check` names the crate, and the release start form of the kernel ([`src/syscall/microkernel/proc_spawn/request.rs:43`](../src/syscall/microkernel/proc_spawn/request.rs#L43 "RELEASE_FORM")) has no wrapper in `userland/libc` and no caller in userland; a wrapper is proposed with the store wiring. The order below is the order the checks have once the store calls them; that wiring is its own unit, listed in the [plan](0003-publish-time-quote-plan.md), and may not land before checks 7, 9 and 10 below.

## The order of the checks

| # | Check | Refusal | State |
|---|---|---|---|
| 1 | the index decodes, its serial is newer than the last one taken, its operator key is trusted, its signature verifies | `Malformed`, `StaleSerial`, `UntrustedOperator`, `SignatureRefused` | today ([`userland/capsule_market/src/ingest/load/load_verified.rs:30-44`](../userland/capsule_market/src/ingest/load/load_verified.rs#L30-L44 "StaleSerial")) |
| 2 | the six install gates: index signature, package present, publisher signature, operator validation, architecture, attestation | the gate reads 0 and the release is not ready | today ([`userland/market_proto/src/readiness.rs:24-31`](../userland/market_proto/src/readiness.rs#L24-L31 "GATES"), [`userland/capsule_market/src/install_ready/checks.rs:57-65`](../userland/capsule_market/src/install_ready/checks.rs#L57-L65 "install_ready")) |
| 3 | BLAKE3 of the package is the package hash | `Package` | today ([`userland/nonos_dev_release_check/src/check.rs:56-59`](../userland/nonos_dev_release_check/src/check.rs#L56-L59 "Package")) |
| 4 | BLAKE3 of the trailer is the trailer hash | `Trailer` | today ([`:60-62`](../userland/nonos_dev_release_check/src/check.rs#L60-L62 "Trailer")) |
| 5 | anchor 3 names a receipt and BLAKE3 of the receipt is that anchor | `NoReceiptNamed`, `ReceiptHash` | today ([`:63-66`](../userland/nonos_dev_release_check/src/check.rs#L63-L66 "ReceiptHash")) |
| 6 | steps 1 to 6 of the receipt check | `ReceiptStep` with the link, field and reason | today ([`:67-70`](../userland/nonos_dev_release_check/src/check.rs#L67-L70 "ReceiptStep")) |
| 7 | step 7, the publish path below | `ReceiptStep` at link 7 | proposed |
| 8 | the program digest of link 3 is the BLAKE3 of the package | `ReceiptOtherElf` | today ([`userland/nonos_receipt_check/src/gate.rs:60-62`](../userland/nonos_receipt_check/src/gate.rs#L60-L62 "OtherElf")) |
| 9 | SHA-256 of the trailer is the trailer digest of link 5 | `ReceiptOtherTrailer` | proposed |
| 10 | the document is a publish document and its `app_key` is the publisher key of the listing | `ReceiptOtherPublisher` | proposed |
| 11 | the capability phrases read strictly, anchor 2 names the root, the trailer opens slot 0 and folds to the root | `Capabilities`, `NoRootNamed`, `NotAppSlot`, `NoFold` | today ([`userland/nonos_dev_release_check/src/check.rs:73-75`](../userland/nonos_dev_release_check/src/check.rs#L73-L75 "folds"), [`userland/nonos_dev_release_check/src/fold.rs:38-45`](../userland/nonos_dev_release_check/src/fold.rs#L38-L45 "NoFold")) |
| 12 | the kernel is asked to enrol: the capabilities are inside the ceiling, the kernel folds the trailer itself, the root is free | `EPERM`, `EINVAL`, the errno of the release rule | today ([`src/syscall/microkernel/workbench_consent/enrol.rs:56-65`](../src/syscall/microkernel/workbench_consent/enrol.rs#L56-L65 "check_release")) |
| 13 | the person approves on the strip the app name, the release, the capabilities and the root | the ask is refused or withdrawn | today ([`src/syscall/microkernel/workbench_consent/enrol.rs:66`](../src/syscall/microkernel/workbench_consent/enrol.rs#L66 "Enrol")) |
| 14 | at every start the kernel measures the image, folds the trailer to an enrolled release root, and holds the child to the pinned capabilities | `NotLocalBuild` and the refusals of the release rule | today ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs:53-63`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L53-L63 "release_for"), [`src/security/local_build/rules_release.rs:34`](../src/security/local_build/rules_release.rs#L34 "release_admit")) |

Checks 3 to 11 are one call of `nonos_dev_release_check::check`, pure and without I/O. Nothing is shown on the strip before check 11 passes. Check 6 today reaches step 7 and stops there for every app of another machine (finding 1 of the main page).

Why the order. The three content hashes come first because they cost one hash each and bind every later byte to the listing the developer key signed. The receipt steps run before the fold so that a refusal names the link that failed. The two new checks sit after step 7 because they compare values step 7 has just verified. Checks 7, 9 and 10 are one change: the gate of the receipt checker has one caller in the tree, the release check ([`userland/nonos_dev_release_check/src/check.rs:24`](../userland/nonos_dev_release_check/src/check.rs#L24 "admit")), and the [plan](0003-publish-time-quote-plan.md) lands the publish path of step 7 in the same commit as the two refusals, so that no commit of the tree passes a publish document without them.

### Step 7 on the publish path (proposed)

Step 7 looks at the first eight bytes of link 7. `NONOSATT` takes the path that exists, unchanged ([`userland/nonos_receipt_check/src/steps/quote.rs:34`](../userland/nonos_receipt_check/src/steps/quote.rs#L34 "quote")). `NONOSPUB` takes the path below. Any other bytes, an empty link included, fail at `document` on the existing path, as today ([`:36-39`](../userland/nonos_receipt_check/src/steps/quote.rs#L36-L39 "document")).

| # | Check | Field | Reason carried |
|---|---|---|---|
| a | the document parses: magic, version 1, every length inside its limit, nothing trailing | `document` | `Format(Short)`, `Format(Trailing)`, `Format(Oversize)`, `Format(Value)`, `Version(n)` |
| b | link 5 is of kind 4 with an empty certificate | `kind` | `Differs`: a publish document speaks for a local-form start only, and a receipt of kind 1 to 3 claims a PCR 14 event this document cannot show |
| c | links 1 to 6 are the build shape: the receipt of a build written again from the program digest, the tree hash and the recipe digest of this receipt and the trailer digest of link 5 is the same bytes | `shape` | `Differs`: a publish document speaks for a receipt that claims no sealed test, no theorem and no outcome, whoever made the quote |
| d | `head` equals the L6 the checker computed from the receipt | `challenge` | `Differs` |
| e | `check_quote` over `attest`, `signature`, `ak_public`, with `Q` computed from `head` and `app_key`, the PCR list 8 and 9, and the values `pcr8` and `pcr9` | `quote` | in the order of the function: `Quote(Malformed)`, `Quote(NotTpmGenerated)`, `Quote(NotAQuote)`, `Binding`, `Signer`, `Signature`, `Selection`, `PcrDigest` |
| f | the qualified signer in `attest` is the qualified name of the publish key: `00 0b` and SHA-256 of `40 00 00 01` and the name, where the name is `00 0b` and SHA-256 of the public area the publish template gives with `ak_public` as its point | `quote` | `Signer`: the key the document carries is not, by its own name, a restricted signing key of the owner hierarchy made from the publish template |

Row e is the function the machine path calls, with other arguments ([`userland/nsh_attest/src/quote/check.rs:33-61`](../userland/nsh_attest/src/quote/check.rs#L33-L61 "check_quote")); the refusals are its own ([`userland/nsh_attest/src/refusal_kind.rs:26-37`](../userland/nsh_attest/src/refusal_kind.rs#L26-L37 "PcrDigest")). Row e alone says nothing about which key signed: the function holds the signer only to the length and algorithm of a SHA-256 name ([`userland/nsh_attest/src/quote/check.rs:45`](../userland/nsh_attest/src/quote/check.rs#L45 "signer")). Row f is new and closes that. By the TPM 2.0 library specification (part 1, names and qualified names) the name of a key is the hash of its public area, and the qualified name of a primary is the hash of the handle of its hierarchy and that name; the owner hierarchy is `0x40000001` ([`src/security/tpm/machine_key/consts.rs:34`](../src/security/tpm/machine_key/consts.rs#L34 "TPM_RH_OWNER")). The public area holds the attributes, the algorithms and the point, so row f ties the signed structure to the template of the [document page](0003-publish-time-quote-document.md) and to the owner hierarchy; a structure signed by a machine key, which is under the endorsement hierarchy, cannot pass it. The developer key is not in the name (the public area holds the point, not the value the point was derived from); `app_key` is bound by `Q`. Row f costs two hashes. It does not show that a TPM holds the key: a key made in software can be given the same public area. It is what a later certificate of the publish key would rest on. The step passes with one new note, `QuotedAtPublish`, which carries `pcr8` and `pcr9` and which every reader prints as "quoted at publish, key not certified". The note `RegistryNotCompared` of the machine path ([`userland/nonos_receipt_check/src/steps/quote.rs:68`](../userland/nonos_receipt_check/src/steps/quote.rs#L68 "RegistryNotCompared")) does not apply: the document carries no registry.

`Admitted` ([`userland/nonos_receipt_check/src/gate.rs:30`](../userland/nonos_receipt_check/src/gate.rs#L30 "Admitted")) gains the trailer digest of link 5 and the `app_key` of a publish document (none for a machine document). `Release` ([`userland/nonos_dev_release_check/src/release.rs:35`](../userland/nonos_dev_release_check/src/release.rs#L35 "Release")) gains the publisher key of the listing, the key the index names for the entry and the publisher signature is verified under ([`userland/marketplace_abi/src/types/entry.rs:46`](../userland/marketplace_abi/src/types/entry.rs#L46 "publisher_pubkey"), [`userland/capsule_market/src/ingest/load/verify_publisher_signatures.rs:38`](../userland/capsule_market/src/ingest/load/verify_publisher_signatures.rs#L38 "publisher_pubkey")). Checks 9 and 10 compare them. A machine document in a release of another machine is refused at check 10: it names no developer key.

## A changed byte

| Where the byte is | Refused at | By |
|---|---|---|
| the index | check 1 | the operator signature |
| a field of the release: a hash, an anchor, a capability phrase | check 2 | the publisher signature, which covers the anchors ([`userland/marketplace_abi/src/codec/write_release_ext.rs:27-28`](../userland/marketplace_abi/src/codec/write_release_ext.rs#L27-L28 "proof_anchors")) |
| the package | check 3 | the package hash |
| the trailer | check 4 | the trailer hash |
| the receipt, any link, the document included | check 5 | anchor 3 |

Those five rows refuse every byte for an attacker who does not hold the developer key. The rows below are for bytes changed by someone who does, and who signs the listing again; they are what the quote adds.

| Where the byte is | Refused at | Reason |
|---|---|---|
| links 1 to 6, to a value the build shape does not have | step 7, `shape` | the receipt is not the receipt of a build |
| links 1 to 6, one of the four free values | step 7, `challenge` | L6 moves and `head` does not |
| `head`, moved to match | step 7, `quote` | `Binding`: `Q` is not the extraData the TPM signed |
| `app_key` | step 7, `quote` | `Binding` |
| `pcr8`, `pcr9` | step 7, `quote` | `PcrDigest` |
| `attest`, `signature`, `ak_public` | step 7, `quote` | `Signature`, or a parse refusal |
| `attest` and `signature` made again under a key of another template or hierarchy | step 7, `quote` | `Signer` |
| a length field, a byte added at the end | step 7, `document` | `Format` |

The machine document has bytes no signature covers, the capsule count and some event data (`userland/nonos_receipt_check/README.md`, lines 60 to 63). The publish document has one such case: for an ECDSA signature `(r, s)` the pair `(r, n - s)` also verifies, and a short `r` or `s` reads the same with or without a leading zero byte ([`userland/nsh_attest/src/quote/sig.rs:46-47`](../userland/nsh_attest/src/quote/sig.rs#L46-L47 "padded")). Either change alters the receipt, so check 5 refuses it; it gives its maker nothing, since the statement signed is the same.

## Replay

| # | Attack | Why it fails |
|---|---|---|
| R1 | The document of one receipt is copied into another receipt. | `head` is not the L6 of the other receipt: `challenge`. With `head` rewritten: `Binding`. |
| R2 | The `TPMS_ATTEST` of a machine document is moved into a publish document. | Its extraData was made under `nonos.attest.bind.v4` from four inputs ([`src/security/attest_doc/binding.rs:60`](../src/security/attest_doc/binding.rs#L60 "qualifying_data")), not under the publish context: `Binding`. It also selects eight PCRs: `Selection`. Its qualified signer is a key of the endorsement hierarchy: `Signer` at row f. And the kernel never signs a publish binding with the machine key. |
| R3 | A publish document is offered where a machine document is expected, in nsh/1 or in a receipt of kind 1 to 3. | The machine parser refuses the magic ([`userland/nsh_attest/src/doc/parse.rs:33-35`](../userland/nsh_attest/src/doc/parse.rs#L33-L35 "Magic")); on the receipt path row b refuses the kind and row c the shape. In nsh/1 the enrolment step would also refuse a key the certificate does not name ([`userland/nsh_attest/src/steps/enrol.rs:46`](../userland/nsh_attest/src/steps/enrol.rs#L46 "EnrolAk")). |
| R4 | Another developer takes the published package, trailer and receipt and lists them under a key of their own. | Check 10: the `app_key` in the document is not the publisher key of that listing. With `app_key` rewritten: `Binding`. To pass, that developer must start the program on a machine of their own and quote it there, which is then a true statement by that developer. |
| R5 | A process on machine A uses operation 16 to have the TPM sign for it. | Only the owner of the keyring endpoint is served, and only while it holds no Network. The kernel copies the receipt once, holds it to the build shape, computes L6 and `Q` itself from that copy, sends `TPM2_Quote` alone on a handle it flushes, and quotes only a receipt of a program it admitted this boot. The caller chooses four values: the program digest (held by check 9), the trailer (held by checks 7 and 8), the tree hash and the recipe digest (covered, and stated as the word of the publisher). |
| R5a | The caller changes the receipt or the trailer in its memory between the checks and the quote. | Nothing reads the memory of the caller after the one copy of check 3; the bytes checked are the bytes quoted. |
| R5b | A Terminal with no person present asks for quotes of app names of its choice and sends them out. | The keyring keeps each document and answers with a hash. A document leaves the keyring only inside the receipt of a publish approved on the strip, once (step 5 of the [document page](0003-publish-time-quote-document.md)). The kernel hands a quote to no holder of Network (check 2 of operation 16). |
| R6 | A keyring that has been taken over asks for a quote under an `app_key` of its choice, or hands documents out with no approval. | It gets a document for a program that was admitted on this machine in this boot, in the build shape, bound to a key whose private half it needs to sign the listing. The keyring derives every developer key of the machine already ([`userland/capsule_keyring/src/devkey/derive.rs:43`](../userland/capsule_keyring/src/devkey/derive.rs#L43 "keypair")), so for signing it gains nothing it did not hold. What it does gain is stated: documents under several developer keys, which carry the clock of limit 3 of the [privacy page](0003-publish-time-quote-privacy.md), with no person asked. It holds no Network itself, so it needs a second process to send them. This is the trust the tree already puts in the keyring for the developer keys, widened by that one item. |
| R7 | A whole old release, every file unchanged, is offered again. | It passes checks 3 to 11: every statement in it is still true, and a receipt carries no freshness (`abi/receipt_chain.md`, lines 143 to 149). What decides which release is offered is the index, by its serial and its two signatures. The quote adds nothing here and is not meant to. |

## Rollback

| # | Attack | Why it fails, or what is left |
|---|---|---|
| B1 | An older index is served. | `StaleSerial` at check 1, once machine B has taken a newer one. |
| B2 | A newer index lists an older release of an app. | Not refused by anything in this design: it needs the operator key and a listing the developer signed. See R7. |
| B3 | The kept list of release roots on machine B is put back to an older one. | Outside this design and open in the tree: a restore takes any list whose seal and layout check, and its generation is recorded and held to no floor ([`src/security/dev_roots/sealed.rs:80`](../src/security/dev_roots/sealed.rs#L80 "restore_list"), [`:108-110`](../src/security/dev_roots/sealed.rs#L108-L110 "after_restore")). The quote neither helps nor harms it. |
| B4 | A document of an older or unknown version is offered. | The parser reads one version and refuses every other with `Version(n)`, the rule of the machine parser ([`userland/nsh_attest/src/doc/parse.rs:36-39`](../userland/nsh_attest/src/doc/parse.rs#L36-L39 "Version")). A later version is a new arm, never a fallback. |
| B5 | The document is taken out, to fall back to a receipt with no quote. | An empty link 7 fails at `document`, as today. No path starts an app of another machine without step 7: the one path that needs no receipt is the start tag, which holds on the building machine alone ([`userland/capsule_market/src/install_ready/checks.rs:82-85`](../userland/capsule_market/src/install_ready/checks.rs#L82-L85 "tagged_here")). |
| B6 | The publisher runs an old loader or kernel when it quotes. | Shown, not refused: `pcr8` and `pcr9` are printed with the note and compared with nothing (open question 3 of the main page). |
| B7 | The TPM of machine A is cleared, or the app moves to a new machine. | The publish key of the app changes. Machine B does not pin the publish key of an earlier release, so the new release checks under the key it carries. Pinning it would lock an app out after a clear and is not proposed. |

## Substitution

| # | Attack | Why it fails |
|---|---|---|
| S1 | Another package under the same listing. | `Package`, check 3. |
| S2 | Another trailer. | `Trailer`, check 4. For a publisher who signs again: check 9 against link 5, then `NoFold`, then the kernel fold. |
| S3 | The receipt of another program. | `ReceiptHash`, check 5. For a publisher who signs again: `ReceiptOtherElf`. |
| S4 | Another document in the same receipt. | `ReceiptHash`. For a publisher who signs again: `challenge` or `Binding`. |
| S5 | The `attest` kept, with a signature and `ak_public` of a key made in software. | Without the developer key: `ReceiptHash`. With it, this passes, and it is the stated limit: no certificate names the publish key, so the quote is the word of the publisher. |
| S6 | A program that was never admitted on machine A. | On a kernel that follows this design, check 9 of operation 16 refuses with `EACCES`. The check holds for the boot, not for the publish: a start by `nonos dev run` earlier in the boot counts. |
| S7 | A program quoted with other required capabilities than its start tag was proved for. | Check 9 of operation 16 compares them exactly. What a person granted the program at the console besides is not part of the statement. On machine B the capabilities of the listing must fold (`NoFold`), are shown on the strip, and are the only ones the release start allows ([`src/security/local_build/rules_release.rs:43-45`](../src/security/local_build/rules_release.rs#L43-L45 "pinned")). |
| S8 | The start tag of machine A offered as the trailer of the release. | The trailer of a release is the v5 path, which operation 16 holds to link 5 (check 7) and folds (check 8). The start tag is checked under the key of machine A alone ([`src/security/local_build/sign.rs:53`](../src/security/local_build/sign.rs#L53 "verify")) and names nothing on machine B. |
| S9 | The store replaces the entry, the publisher key and every file with those of another publisher. | Each check passes for that other publisher, whose quote it then is. What the person sees on the strip is the name, the release, the capabilities and the root of what will run; trust in the operator key is gate 1 and is not changed by this design. |
| S10 | A receipt that claims sealed tests that passed, theorems that held, outcomes or another origin, for a program that did start on machine A. | On machine A check 7 of operation 16 refuses it: the kernel quotes the build shape alone. On machine B row c of step 7 refuses it whoever signed. The tree hash and the recipe digest stay the word of the publisher and are shown as such. |

## What the refusals look like to the person (proposed)

`nonos_dev_release_check::sentence` gives one plain sentence for each refusal ([`userland/nonos_dev_release_check/src/say.rs:27`](../userland/nonos_dev_release_check/src/say.rs#L27 "sentence")). The two new refusals get one each: "The trailer is not the one the receipt of the build names." and "The receipt was quoted for another publisher key than the one that signed this release." A refusal of step 7 is printed as today, with its link, field and reason.
