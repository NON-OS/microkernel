# NONOSATT version 6: binding, release set and production

This page covers how a document is bound to the quote, the release set it names, and how the kernel produces a document.

## The binding

The kernel hands the TPM, as `qualifyingData`, a value that folds the
challenge, the registry root, the release set and the DMA posture
([`src/security/attest_doc/binding.rs:60`](../../src/security/attest_doc/binding.rs#L60 "qualifying_data"), context
[`src/security/attest_doc/binding.rs:23`](../../src/security/attest_doc/binding.rs#L23 "BIND_CONTEXT")):

```
qualifying_data = BLAKE3(
    "nonos.attest.bind.v4"
    || challenge                  (32)
    || registry_root              (32)
    || release_set                (32)
    || iommu_vendor               (u8)
    || iommu_enforcing            (u8, 0 or 1)
    || unconfined_grants          (u32 BE)
    || identity_devices           (u32 BE)
)                                 = 32 bytes
```

The `extraData` of the quote is this value. A verifier recomputes it from the
fields of the document itself and compares. Replacing the challenge, the root, the
release set or any posture value gives a different value than the one the TPM signed
([`userland/nsh_attest/src/quote/check.rs:42`](../../userland/nsh_attest/src/quote/check.rs#L42 "extra")). The client compiles the binding file of the kernel
unchanged ([`userland/nsh_attest/src/steps/mod.rs:22`](../../userland/nsh_attest/src/steps/mod.rs#L22 "binding")).

## The release set

The release set names the capsule images running, and nothing else: no
pid, cap, start order or count of copies
([`src/security/attest_registry/release_set.rs:28`](../../src/security/attest_registry/release_set.rs#L28 "release_set"), domain
[`src/security/attest_registry/release_set.rs:24`](../../src/security/attest_registry/release_set.rs#L24 "RELEASE_DOMAIN")).

```
release_set = BLAKE3(
    "nonos.attest.release-set.v1"
    || distinct_count             (u32 BE)
    || measurement_1 .. measurement_n   (32 each, ascending byte order, each once)
)
```

The measurements are those of every registry entry but that of the firmware
(pid 0). A client recomputes it from the registry entries it is sent and
refuses a document whose `release_set` differs
([`userland/nsh_attest/src/steps/registry.rs:53`](../../userland/nsh_attest/src/steps/registry.rs#L53 "set_of"), [`userland/nsh_attest/src/steps/registry.rs:65`](../../userland/nsh_attest/src/steps/registry.rs#L65 "set_of")). The client compiles
`release_set.rs` and the registry `format.rs` of the kernel unchanged
([`userland/nsh_attest/src/steps/mod.rs:28`](../../userland/nsh_attest/src/steps/mod.rs#L28 "release_set")).

## Production

The kernel produces a document as follows
([`src/security/attest_doc/produce.rs:39`](../../src/security/attest_doc/produce.rs#L39 "produce")):

1. It refuses if the registry is incomplete ([`src/security/attest_doc/produce.rs:43`](../../src/security/attest_doc/produce.rs#L43 "registry_complete")).
2. It reads the registry root, the release set and the DMA posture once, and computes the
   binding from them ([`src/security/attest_doc/produce.rs:46`](../../src/security/attest_doc/produce.rs#L46 "registry_root")).
3. Under the lock every PCR 14 extend takes, it copies the log and takes
   the quote, so the log carried is the one whose events the quoted PCR 14
   holds ([`src/security/attest_doc/produce.rs:52`](../../src/security/attest_doc/produce.rs#L52 "with_events")).
4. It reads the eight PCRs, then quotes them, then checks the quote: the
   quote must answer the binding, select exactly the eight PCRs in the
   SHA-256 bank, and sign the digest of the values read. If a PCR moved
   between the read and the quote, it takes the pair once more. A second
   disagreement is refused ([`src/security/attest_doc/produce_quote.rs:33`](../../src/security/attest_doc/produce_quote.rs#L33 "TRIES"), [`src/security/attest_doc/produce_quote.rs:56`](../../src/security/attest_doc/produce_quote.rs#L56 "quote_with"), [`src/security/attest_doc/produce_judge.rs:33`](../../src/security/attest_doc/produce_judge.rs#L33 "judge")).
5. It refuses if the registry became incomplete before the quote
   ([`src/security/attest_doc/produce.rs:60`](../../src/security/attest_doc/produce.rs#L60 "registry_complete")).
6. It writes `registry_complete` = 1 and `capsule_count` = the
   count of the registry ([`src/security/attest_doc/produce.rs:71`](../../src/security/attest_doc/produce.rs#L71 "registry_complete")).

- A log over 1 048 576 bytes is refused, never cut
  ([`src/security/attest_doc/document_consts.rs:47`](../../src/security/attest_doc/document_consts.rs#L47 "MAX_LOG"), [`src/security/attest_doc/log.rs:42`](../../src/security/attest_doc/log.rs#L42 "LogTooLarge")).
- When the loader carried no log, the document carries an empty log, and
  a verifier that needs the log refuses it ([`src/security/attest_doc/log.rs:35`](../../src/security/attest_doc/log.rs#L35 "tcg_log")).
