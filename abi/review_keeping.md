# NRV1: identity, writing and carrying

This page covers reviewer identity and how many reviews are kept, writing a
review on this machine, and carrying reviews to another.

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
