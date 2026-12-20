# NONOSATT version 6: binding, release set and production

This page covers how a document is bound to the quote, the release set it names, and how the kernel produces a document.

## The binding

The kernel hands the TPM, as `qualifyingData`, a value that folds the
challenge, the registry root, the release set and the DMA posture:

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
release set or any posture value gives a different value than the one the TPM signed.

Implemented in: `src/security/attest_doc/binding.rs` (compiled unchanged into `userland/nsh_attest/src/steps/mod.rs`).

## The release set

The release set names the capsule images running, and nothing else: no
pid, cap, start order or count of copies.

```
release_set = BLAKE3(
    "nonos.attest.release-set.v1"
    || distinct_count             (u32 BE)
    || measurement_1 .. measurement_n   (32 each, ascending byte order, each once)
)
```

The measurements are those of every registry entry but that of the firmware
(pid 0). A client recomputes it from the registry entries it is sent and
refuses a document whose `release_set` differs.

Implemented in: `src/security/attest_registry/release_set.rs`, `src/security/attest_registry/root.rs` (compiled unchanged into `userland/nsh_attest/src/steps/mod.rs`), `userland/nsh_attest/src/steps/registry.rs`.

## Production

The kernel produces a document as follows:

1. It refuses if the registry is incomplete.
2. It reads the registry root, the release set and the DMA posture once, and computes the
   binding from them.
3. Under the lock every PCR 14 extend takes, it copies the log and takes
   the quote, so the log carried is the one whose events the quoted PCR 14
   holds.
4. It reads the eight PCRs, then quotes them, then checks the quote: the
   quote must answer the binding, select exactly the eight PCRs in the
   SHA-256 bank, and sign the digest of the values read. If a PCR moved
   between the read and the quote, it takes the pair once more. A second
   disagreement is refused.
5. It refuses if the registry became incomplete before the quote.
6. It writes `registry_complete` = 1 and `capsule_count` = the
   count of the registry.

- A log over 1 048 576 bytes is refused, never cut.
- When the loader carried no log, the document carries an empty log, and
  a verifier that needs the log refuses it.

Implemented in: `src/security/attest_doc/produce.rs`, `src/security/attest_doc/produce_quote.rs`, `src/security/attest_doc/produce_judge.rs`, `src/security/attest_doc/log.rs`.
