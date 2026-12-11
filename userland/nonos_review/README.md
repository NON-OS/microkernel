# nonos_review

NRV1: a review of one release of a Marketplace listing, written on a
machine that installed it, bound to the install receipt that machine holds
and signed with its review key. The format is `abi/review.md`.

## What it gives

- `Review`: stars, release hash, receipt hash, time, key, listing id, text.
- `sign(review, key)`: the signed record, refused when any field is one a
  reader would refuse, or the key is not the one the review names.
- `read(bytes)`: the review, or `Refused`, whose `said()` is the sentence a
  person reads.
- `id(record)`: BLAKE3 of the record, the name machines exchange.
- `tag(listing, receipt)`: what the writing machine keys one review per
  receipt by. Only the writer can check a receipt, so a reader keys by
  listing and key instead (`abi/review.md` section 5).

## What it refuses

Every cut and every pad, another magic or version, reserved bytes set,
stars outside 1 to 5, a release of zero, a time of 0 or from 2100 on, a
listing id outside its characters, text that hides or reorders words or
stacks more than four combining marks on a letter, and any signature that
is not the named key over the domain and the record. The small-order and
non-canonical Ed25519 forms are refused by `nonos_ed25519`, whose own tests
cover each form; `tests/review/edges.rs` checks the ones a review can carry.

## Tests

All in one binary, `tests/review/`, so the helpers in `support/` are shared:

- `read.rs`: a review reads back as written, laid out as the ABI says, at
  the largest size; signing is deterministic; the id and the tag.
- `refused.rs`: every cut, the pad, every single-bit flip, each head field,
  a foreign key, a signature without the domain.
- `fields.rs`: each field the writer refuses, refused again when a record
  with it is signed by hand with no check (`support/forge.rs`), the last
  second before 2100, and the words of each refusal.
- `text.rs`: 44 hidden characters written out apart from the table, and
  each end of each range of the table, refused both ways; the run of
  combining marks; real writing kept: joiners, emoji, right to left,
  Vietnamese marks, CJK, empty.
- `edges.rs`: the identity key and signature, S plus the group order, and
  a zero signature.

The fuzz target `fuzz/fuzz_targets/nrv1.rs` reads any bytes, and lays out
again what it reads: the input, byte for byte. It ran one hour on the
reader as it ships, 18.5 million inputs with no crash; `fuzz/corpus/nrv1`
is that run, minimised (140 inputs). Run it with
`cargo +nightly fuzz run nrv1 corpus/nrv1 -- -max_len=1400` in `fuzz/`.

## Open

Version 2, with a proof that its writer holds a receipt without naming it,
waits for the anonymous membership statement (E-7a).
