# ADR 0003, privacy: what the publish quote shows of machine A

**Status:** accepted, 2026-12-14 (proposed 2026-12-11). Part of [ADR 0003](0003-publish-time-quote.md). Statements about the publish document are proposed; statements about the tree cite a line; statements about the TPM name the specification and the test that holds them.

## The rule the design starts from

The kernel gives the machine document to no process that holds Network, and says why: the quote is signed by a key derived from the endorsement seed, the same on every boot and across a reinstall, so whoever holds it holds a hardware identifier ([`src/syscall/contract/cap_table/mk.rs:56-65`](../src/syscall/contract/cap_table/mk.rs#L56-L65 "MkAttestDoc"), [`src/syscall/caps/checks/system.rs:59-63`](../src/syscall/caps/checks/system.rs#L59-L63 "can_attest_doc")). The developer key is derived for one app from the machine root of the keyring and the app name, so two apps of one machine share no key ([`userland/capsule_keyring/src/devkey/derive.rs:29-45`](../userland/capsule_keyring/src/devkey/derive.rs#L29-L45 "CONTEXT")).

A receipt is public: the store holds it and every machine that installs the app fetches it. So the bar for the publish document is the bar of the developer key: **a reader of two published apps must not learn from the documents that one machine made both**, and a reader of one must learn nothing that names the machine. The publish document is a TPM quote that does reach a holder of Network, the Terminal, and through it the store. The kernel rule itself is kept: operation 16 hands the quote to the keyring, which holds no Network, and refuses a caller that does (check 2 of the [document page](0003-publish-time-quote-document.md)). The document goes on to the Terminal only inside the receipt of a publish the person approved on the strip, whose line says that the release carries a quote of this machine. The rest of this page is what that approved document shows, and where it falls short of the bar.

## Who sees the document

The store operator, machine B, and anyone who reads the store see the same bytes: the receipt as listed. Nothing else is sent anywhere. The kernel and the keyring make no network call for a quote; the keyring holds no Network capability (bit 2 is clear in `0x10000038`, [`userland/capsule_keyring/Capsule.mk:20`](../userland/capsule_keyring/Capsule.mk#L20 "CAPSULE_REQUIRED_CAPS"); the bit is [`src/security/local_build/rules_admit.rs:26`](../src/security/local_build/rules_admit.rs#L26 "NETWORK")). The store learns nothing machine B does not.

## Each thing the document shows, and why it is there

| Item | What a reader learns | Why it is there |
|---|---|---|
| `head` | nothing new: L6 is computed from the receipt | so the document can be read alone |
| `app_key` | nothing new: it is the publisher key of the listing | it is half of what the quote binds; check 10 of the verifier compares it |
| `ak_public`, and the qualified name of the signer inside `attest` | one P-256 point for each pair of (TPM owner seed, developer key). Two releases of one app made on one TPM share it. Two apps do not, and the point is not the machine key or a function of it that a reader can compute. | a verifier needs the key to check the signature; a fixed key for an app is what a later certificate or device proof would name |
| `pcr8` | today a constant: the one extend of PCR 8 in the loader is a fixed probe string ([`nonos-bootloader/src/security/check/tpm.rs:27-28`](../nonos-bootloader/src/security/check/tpm.rs#L27-L28 "PCR_BOOTLOADER")), and the function that would measure the loader into it has no caller ([`nonos-bootloader/src/security/tpm_extend/components.rs:23`](../nonos-bootloader/src/security/tpm_extend/components.rs#L23 "measure_boot_components")) | the verifier model holds PCR 8 to a release ([`userland/nsh_attest/src/policy/types.rs:25-31`](../userland/nsh_attest/src/policy/types.rs#L25-L31 "pcr8")); carrying it now means a loader that starts to measure itself needs no new document version |
| `pcr9` | which kernel ran, and under which root it was admitted. It is always a development kernel, since a release image cannot publish (the [document page](0003-publish-time-quote-document.md), "A development kernel alone"). The value is the same on every machine that runs one development image ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:70-73`](../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L70-L73 "PCR9")) | it is the statement of the quote: this kernel admitted the program |
| the clock in `attest` | the time in milliseconds the TPM has been powered since it was last cleared, and one flag | not wanted; every structure a TPM signs carries it. See the next section. |
| the reset count, the restart count and the firmware version in `attest` | by the specification, each real value plus an offset fixed for the signing key: nothing across two apps, and the differences across two releases of one app (below) | not wanted; part of the structure |
| the selection and the PCR digest in `attest` | nothing new: both follow from `pcr8` and `pcr9` | part of the structure |
| that a document is there at all | machine A has a TPM, and its owner hierarchy could be used | a machine without one cannot publish to another machine |

### What the publish key does and does not link

Stated limit 1. **Releases of one app are linked** while the TPM is not cleared. The developer key links them already, so the reader learns nothing more about who published. The reader does learn something about the machine between the two releases: how many times it was reset and restarted, and whether its TPM firmware changed (the counters, below).

Stated limit 2. **A change of TPM state is visible.** If release 2 of an app carries another publish key than release 1 under the same developer key, a reader learns that the TPM was cleared, or that the keyring moved to another machine, between the two. This is one bit about the history of the machine and names nothing. It is the price of deriving the key and storing nothing.

What is not linked: two apps. Their publish keys come from one seed and two templates. By the TPM 2.0 library specification (part 1, primary key creation) the template, the unique field included, is an input of the derivation, so the two public points are unrelated to a reader without the seed. The [plan](0003-publish-time-quote-plan.md) holds this on a software TPM as far as a test can: two developer keys give two points, one developer key gives one point across restarts, and neither equals the machine key.

### The counters (from the specification, to be held by a test)

By the TPM 2.0 library specification (part 2, `TPMS_ATTEST`, and the attestation clause of part 1), when the signing key is not in the endorsement or platform hierarchy the TPM obfuscates `resetCount`, `restartCount` and `firmwareVersion` with a value derived from the name of the key. The publish key is in the owner hierarchy and each app has its own key and name, so these three fields differ between two apps of one machine and do not give the real firmware version. The obfuscation is one offset for each key, the same in every quote of that key. Two releases of one app are signed by one key, so the difference of their fields is the real difference: a reader learns how many times the TPM was reset and how many times it was restarted between the two releases, and that the firmware version changed, by how much in its own numbering. This says how the machine was used between two publishes of one app and names nothing; it is part of limit 1. Nothing in this design removes it short of the form without a TPM structure (limit 3, way 1). The machine key is in the endorsement hierarchy ([`src/security/tpm/ak/create.rs:28`](../src/security/tpm/ak/create.rs#L28 "TPM_RH_ENDORSEMENT")), where they are given in clear; this is one more reason the publish key is not a child of it. The tree has no line to cite for the obfuscation, so the plan lists the test: quote under two publish keys and under the machine key on a software TPM in one power cycle, and compare the three fields; then quote twice under one publish key with a reset of the software TPM between, and see that the reset count moved by one.

## Stated limit 3: the TPM clock

The `clock` field is not obfuscated for any key. It is a counter of powered-on milliseconds that only `TPM2_Clear` resets (part 2, `TPMS_CLOCK_INFO`).

What a reader can do with it. A listing carries its publish time ([`userland/nonos_dev_listing/src/seal.rs:90`](../userland/nonos_dev_listing/src/seal.rs#L90 "published_at_ms")), and the store sees the upload time in any case. For two documents of one machine made in one powered-on stretch, the difference of the two clocks equals the difference of the two publish times, to the seconds the person took at the strip. For a machine that is never switched off, publish time minus clock is one value for every app it ever publishes. So:

- two apps published from one machine without a power cycle between them can be linked with good confidence by anyone who reads the store;
- for a machine that stays on, the link holds across all its apps, and the constant is close to an identifier of the machine until the next clear or power cycle;
- across a power cycle of unknown length the relation is only an inequality (the clock gains less than the wall time), which narrows candidates and proves nothing.

This breaks the bar set at the top of this page for those cases. It is stated here and not designed away, and the review must weigh it (open question 2 of the main page). The ways to close it, none proposed as the decision:

1. **No TPM structure.** A key of the owner hierarchy that is not restricted and whose policy is `PolicyPCR` over PCR 8 and 9 can sign `Q` with `TPM2_Sign`. No `TPMS_ATTEST` is made, so no clock, counter or firmware version leaves the machine. The PCR values would then be held by the policy in the name of the key, which a verifier can read only from a certificate of that key, and no such certificate exists today. Until one does, both forms rest on the word of the publisher, and this one shows less. Its cost is that link 7 would no longer hold a TPM quote, which is what the request and `abi/receipt_chain.md` ask for, and that `check_quote` would not be reused.
2. **A rule in the Terminal**: one publish for each powered-on stretch, or a warning before a second. It narrows the first case and does nothing for a machine that stays on.
3. **Coarser listing time.** Rounding the publish time in the listing does not help: the store sees the upload.

## What the document does not carry

Against the machine document, which the kernel fills in [`src/security/attest_doc/produce.rs:62-77`](../src/security/attest_doc/produce.rs#L62-L77 "ak_public"):

| Left out | What it would show |
|---|---|
| the machine key and any quote signed by it | the hardware identifier for the life of the TPM (finding 3 of the main page) |
| the endorsement key | the same, and the TPM maker |
| the firmware event log ([`src/security/attest_doc/log.rs:35`](../src/security/attest_doc/log.rs#L35 "tcg_log")) | firmware versions, boot paths, device paths |
| PCR 0, 1, 2, 4 and 7 ([`userland/nsh_attest/src/consts.rs:30`](../userland/nsh_attest/src/consts.rs#L30 "QUOTED_PCRS_V4")) | a fingerprint of the firmware, option ROMs and Secure Boot state of the machine |
| PCR 14, the registry root, the release set and the capsule count | which capsules and apps were admitted on machine A in this boot |
| the DMA posture | the IOMMU vendor, so the CPU family, and two counts of devices and grants that go around it |
| the local-build root and the start tag | a value fixed for machine A ([`src/security/local_build/identity.rs:45`](../src/security/local_build/identity.rs#L45 "derive_for_kernel")); anchor 1 of the listing already carries only the BLAKE3 of the tag |
| the exit status and the run time of the app | what the program did on machine A |

## Stated limit 4: a kernel built by the publisher

`pcr9` is shared by every machine that runs one image. Only a development image can publish, so the value puts the publisher in the set of people who run that development image, a smaller set than the users of a release. A person who builds a kernel of their own has a `pcr9` no one else has. Every app that person publishes while running that build carries it, and a reader can link those apps. This follows from what the quote is for, naming the kernel that admitted the program, and cannot be removed without removing the statement. Proposed: before the consent the Terminal prints one sentence on this limit, every time, and after the approval it prints `pcr9` beside the receipt it wrote; it cannot print the value sooner, since it holds no document before the approval. No machine holds a list of release values to compare the value with (open question 3 of the main page).

## Inside machine A

- The table of local admissions (the [document page](0003-publish-time-quote-document.md), check 9) holds the measurement of each program started in the local form in this boot and the capabilities its tag was proved for. No process reads it. The keyring can learn from operation 16 only whether a program whose receipt and trailer it already holds was admitted in this boot; the Terminal that asks has just started it.
- The Terminal holds Network ([`userland/capsule_terminal/Capsule.mk:24`](../userland/capsule_terminal/Capsule.mk#L24 "CAPSULE_REQUIRED_CAPS")). Before the person approves a publish it receives 32 bytes for each request, the BLAKE3 of a receipt it does not hold, and no document: it can ask for quotes of any app name at the pace of the machine and has nothing to send out but those hashes. After an approval it receives the one receipt of that publish, once. That is the intent: the document is made to be published, and the person said yes to this one on the strip. So the clock of limit 3 leaves the machine once for each approved publish and never on the word of the Terminal alone.
- The keyring holds each kept receipt until its ask is answered or goes stale, then wipes it. It holds no Network. A keyring that has been taken over can hand documents out with no approval; this is R6 of the [verifier page](0003-publish-time-quote-verifier.md).
- The kernel keeps no publish key, handle or public point after the call, so a later reader of kernel memory finds none.

## Summary of what leaves machine A through the document

No value that is stable for the machine across apps, with two stated exceptions: the TPM clock relation of limit 3, and `pcr9` for a publisher on a kernel of their own build (limit 4). For one app across releases: the publish key and the differences of the three counters (limit 1), and the bit of limit 2. No document leaves the keyring without an approval on the strip.
