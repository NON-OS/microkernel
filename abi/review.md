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

## 2. Encoding

All integers are little-endian. A record is a 116-byte head, the listing
id, the text and a 64-byte signature, with nothing after it.

| offset | size | field | rule |
|---|---|---|---|
| 0 | 4 | magic | `NRV1` |
| 4 | 1 | version | 1 |
| 5 | 1 | stars | 1 to 5 |
| 6 | 2 | reserved | 0 |
| 8 | 32 | release | BLAKE3 of the package reviewed, not zero |
| 40 | 32 | receipt | BLAKE3 of the install receipt of the writer |
| 72 | 8 | written at | unix seconds, 1 to 4,102,444,799 (before 2100) |
| 80 | 32 | key | the Ed25519 review key |
| 112 | 2 | listing length | 1 to 128 |
| 114 | 2 | text length | 0 to 1024 |
| 116 | n | listing id | `a` to `z`, `0` to `9`, `.`, `-`, `_` |
| 116 + n | m | text | UTF-8, see below |
| 116 + n + m | 64 | signature | Ed25519, R then S |

The largest record is 1,332 bytes.

The text keeps newlines. It holds no other control character, and none of
the characters `userland/nonos_review/src/hidden.rs` lists:

- every format character (category Cf) but the joiners U+200C and U+200D:
  marks of direction and isolates, number signs that change the digits
  after them, invisible format controls and the tag characters;
- characters drawn as nothing or as a space that is not one: U+00AD,
  U+034F, U+115F, U+1160, U+17B4, U+17B5, U+180B to U+180F, U+2028,
  U+2029, U+2800, U+3164, U+FFA0, U+FFF0 to U+FFFC, U+16FE4;
- variation selectors other than the emoji ones U+FE0E and U+FE0F;
- private use, the noncharacters, the unassigned planes 4 to 13, and
  planes 14 to 16 whole (tag characters, variation selectors, private use).

A letter carries at most four combining marks in a row, counted across the
mark ranges `COMBINING` lists: the general blocks and those of Latin,
Cyrillic, Hebrew, Arabic, Thai, Lao and kana. The marks of the scripts of
India are not counted, as a cluster there may hold more and those scripts
do not stack marks without end. So no review draws over the lines around
it. A code point assigned after this list was made is drawn by the
font or as a box, never as nothing. What a card shows is what was signed.

## 3. The signature

The signature is Ed25519 by the key at offset 80 over the 16 bytes
`NONOS.review.v1` followed by a zero byte, then every byte of the record
before the signature. The domain keeps a review signature from being taken
for a signature of any other record.

The reader is strict. It refuses a key or an R of small order, a key or R
whose y is not reduced, and an S not below the group order, so a signature
has one form and verifies for one message.

## 4. Reading

A record is read whole or refused. The reader refuses, each with its own
words:

1. a record shorter than the head, or not exactly the length its head names
   (a listing length past 128 is refused as the listing, and a text length
   past 1024 as the text, before the length is checked);
2. another magic;
3. another version;
4. a reserved byte that is not zero;
5. stars outside 1 to 5;
6. a release of zero: a release pinned by its chunk root alone carries a
   package hash of zero, and a review of it would match every such
   release;
7. a time of 0, or in or after the year 2100, so the time stays a date a
   clock can read;
8. a listing id empty, longer than 128 bytes or outside its characters;
9. a text that is not UTF-8, is longer than 1024 bytes or holds a character
   section 2 excludes;
10. a signature that is not the key over the domain and the record.

The writer refuses the same fields before it signs, so no machine signs a
record another would refuse. A refused record is never stored, counted or
shown.

## 5. Identity, and how many reviews are kept

- The id of a record is the BLAKE3 of all its bytes: the name of one record.
- The tag of a record is BLAKE3 in derive-key mode, context
  `NONOS review tag v1`, over the length of the listing id as a `u64`, the
  listing id and the receipt hash: the name of one receipt of one listing.
- A machine reading reviews from others cannot check a receipt, so a tag
  says nothing to it: anyone can copy a receipt hash. It keeps at most one
  review per listing and key instead. A review from a key already kept for
  that listing replaces the kept one only when it was written later; one
  written at the same time or earlier is refused as held.
- Reviews from others are kept in a bounded pool, 40 for a listing and 512
  in all. All 40 of a listing fit one answer at the largest record, so a
  card counts every review kept. When the pool is full, the review that arrived first goes, so a
  flood of reviews can push old ones out but never closes the pool. The
  newest review is the one that arrived last, not the one that claims the
  latest time.
- The market keeps the pool in one file, `/nonos/marketplace/local/reviews.nrvs`,
  written whole after each change: a 2-byte count, then for each review in
  the order it arrived a 2-byte length and the record. On the next boot
  each record is read and checked again before it is kept. The file is
  not written until it was read or found absent; a file that is there but
  cannot be read is asked for again; a write goes to a side file and takes
  the place of the file in one rename; and a file that does not read as
  reviews is set aside whole before anything is written over it. So no
  failure wipes the reviews of earlier boots.

## 6. Writing a review here

- The market holds the review key of the machine: an Ed25519 seed made
  once from the random source of the kernel, kept in
  `/nonos/marketplace/local/review.key`, a folder only the market reaches.
  The key is kept on the disk before any review is signed with it.
- A review is written only on `OP_WRITE_REVIEW` (14), which the market
  takes only from the desktop shell, after the person saw the stars and
  the words in its prompt and clicked. Its body is `u32 len | listing |
  u8 stars | text`.
- The Marketplace window composes it (`w`, up to 280 printable
  characters) and asks the shell to show it with `OP_ASK_REVIEW`
  (0x0018), the same body. The shell checks the listing id, the stars
  and the words by section 2, on one line, before the prompt rises, so
  the person reads exactly what gets signed, and a window that is not
  the Marketplace cannot raise it.
- The market writes it only for an app the kernel reports installed, and
  names the release an install of it takes, the first of its listing. A
  release pinned by its chunk root alone names no package and gets no
  review.
- The receipt of a review written here is BLAKE3 keyed with a key
  derived (context `NONOS install receipt key v1`) from the secret seed
  of the review key, over `NONOS install receipt v1`, the length of the
  listing id as a `u64`, the listing id and the package: this machine,
  this app, this release. Every input but the seed is public, so no
  other machine can make it.
- The machine keeps one review per app, its latest, in a space of its own
  (128 apps), so no review from another machine pushes it out; it is
  kept in `reviews.mine.nrvs` as the other reviews are kept. A review
  that replaces one is written at least a second after it, as every
  reader asks. A review the disk does not take is not kept: the answer
  is `EIO` (-5), and nothing is written before the kept reviews are read
  back (`ESTALE`).
- A review kept as written here must be signed by the review key of this
  machine and name a receipt made with its receipt key; a review planted
  in `reviews.mine.nrvs` is refused when the file is read, so it is never
  shared as written here.
- A kept key file that is not 32 bytes is set aside to `review.key.bad`
  before a new key is made, never written over; a new key that did not
  reach the disk is taken back, so no review is signed by a key the next
  boot does not have.
- `OP_GET_REVIEWS` answers `u16 mine` and then the records as section 5
  lays them out: the first `mine` were written here.

## 7. Carried between machines

- The City carries reviews over the Agora (`city_agora`, frame kind 6,
  `Review`: the sender address and the record, at most 916 bytes, so a
  review longer than that stays on its machine; the window of the
  Marketplace writes at most 280 characters, well inside it).
- It asks the market for the reviews written here with
  `OP_SHARE_REVIEWS` (15), from the City only: `u16 from`, answered
  `u16 total` and the records from `from` on that fit one answer. It sends
  each to each peer once and all again each hour.
- A review from a peer is put with `OP_PUT_REVIEW`. The City takes at most
  32 an hour from one address and 256 from all, so a flood from one peer
  or from many made-up addresses is cut before the market; the market
  then bounds what it keeps (section 5).
- Only reviews written on a machine leave it: a City does not pass on
  what it was sent, so a review reaches the peers of its writer.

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
