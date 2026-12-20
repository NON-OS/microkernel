# NRV1: a review of a Marketplace release

A review is stars and words about one release of a Marketplace listing. It
is written on a machine that installed that release, bound to the install
receipt that machine holds, and signed with the review key of that machine.
Any machine can read it and check the signature. No server keeps reviews,
ranks them or removes them: each machine keeps the reviews it has read and
checked, and the person reading decides what to believe.

The writer and the reader are the crate `userland/nonos_review`. They are
the only code that makes or reads these bytes.

## 1. What a review says, and what it does not

- It names the release by the BLAKE3 of its package, so a review of one
  release is never shown as a review of another.
- It names the install receipt of the writing machine by its BLAKE3. Only a
  machine that holds the same receipt can check it; any other machine
  cannot tell whether that receipt exists, and its card says the review was
  not checked on this machine.
- It names the review key that signed it. A review is therefore linked to
  that key and to that receipt: it is not anonymous. A later version (2)
  adds a proof, from the anonymous membership statement of the privacy
  release table (E-7a), that its writer holds a receipt, without naming
  either. Version 1 claims no anonymity, and no screen says it does.

## Parts

- [Encoding, the signature, and reading a review](review_format.md)
- [Identity, writing a review, and carrying reviews between machines](review_keeping.md)

## 8. Where this comes from

- The fixed numbers: `userland/nonos_review/src/consts.rs`.
- The writer: `userland/nonos_review/src/record.rs` and `userland/nonos_review/src/sign.rs`.
- The reader: `userland/nonos_review/src/read.rs`, the field rules
  `userland/nonos_review/src/words.rs`, the words of each refusal `userland/nonos_review/src/refused.rs`.
- The id and the tag: `userland/nonos_review/src/tag.rs`.
- The pools, their files, the key, the writer and the pages shared:
  `userland/capsule_market/src/reviews/`.
- The carrying: `userland/city_agora/src/carry.rs`,
  `userland/capsule_city/src/city/agora/reviews.rs`.
- The Ed25519 verifier: `userland/nonos_ed25519/src/signature.rs`.
