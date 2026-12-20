# Agora threats

What an attacker can try against the Marketplace (the Agora window, the
market service `market.index`, the review prompt of the shell and the
reviews the City carries), what stops each attempt, where in the code, and
which test fails if the defence is taken out. Part of
[Security](README.md).

## Who attacks

- An app on this machine. It can send IPC to any service; the kernel
  stamps the sender pid, which a service checks against the pid of a
  named service.
- A peer over the Agora: any Nym address, real or made up, as many as it
  likes, sending any bytes.
- The publisher of a catalogue or of a local app, and anyone who copies
  an old signed blob.
- A disk that fills, or a machine that stops at any point.

Out of scope here: the kernel and the capability check (see
[Capsule isolation](capsule-isolation.md)), the mixnet itself (see
[the Nym transport](anonymity-transports-nym.md)), and NOX transfers (see
[Private NOX transfers](private-transfers.md)).

## Catalogue and installs

| Attack | Stopped by | Where | Proof |
|---|---|---|---|
| A forged or altered catalogue | Ed25519 signatures under the committed operator key | `userland/capsule_market/src/ingest/load/load_verified.rs` | `userland/market_proofs/tests/boot_index_host/verify.rs` |
| An older signed catalogue played back | Only a higher serial replaces the one held | same | same |
| A local app posing as a system app | Local ids start with `community.`; an id the catalogue holds is `E_EXIST` | `userland/capsule_market/src/ingest/load/local.rs` | `userland/market_proofs/src/local_publish_tests/ingest.rs` |
| A local index claiming the operator vouched for it | Refused, `E_INVAL` | same | same |
| A local index signed by another key | Refused, `E_KEYREJECTED` | same | same |
| A release shown as rebuilt elsewhere when it was not | Only `reproduced(anchor, package hash)` of the registry, read through settle, says so; a word that is no anchor reads false, and a refuted digest is read again within 30 minutes | `userland/capsule_market/src/work/rebuilt.rs` | `userland/market_proofs/src/work/tests/rebuilt.rs` |
| An app sends a transaction, reads the chain or fetches an escrow through settle, reaching the network without Network | Settle takes each op only from the names its caller table lists, by the pid the kernel stamped, and answers EPERM to any other | `userland/settle_proto/src/callers.rs`, `userland/capsule_nox_settle/src/server/gate.rs` | `userland/settle_proto/tests/callers.rs`, `userland/settle_proto/tests/admitted.rs`; on a booted image, `settle-escape` of the self-test asks five of them as an app ([self-test.md](self-test.md)) |
| One RPC host lies about a rebuild, a claim or an order | Settle reads reproduced, claimOf, orderOf and credit from a second host too and answers EIO when the two differ, so the reading stays unread | `userland/settle_proto/src/two_hosts.rs`, `userland/capsule_nox_settle/src/handlers/read.rs` | `userland/settle_proto/tests/two_hosts.rs` |
| One RPC host forges a receipt to pass off an unpaid install | Settle proves the order a Purchased event names from Settlement storage at the anchor; an order unlike the event is EIO | `userland/capsule_nox_settle/src/chain/paid_order.rs`, `userland/capsule_nox_settle/src/handlers/purchased.rs` | `userland/wallet_proofs/tests/settle_paid_order.rs` |
| One RPC host forges a receipt to pass off an unopened channel | Settle takes a ChannelOpened event only once a second host proves the same one; another event or none there is EIO | `userland/settle_proto/src/receipt.rs`, `userland/capsule_nox_settle/src/handlers/opened.rs` | `userland/settle_proto/tests/receipt.rs` |
| An install answered ready while a gate it shows fails, or a gate shown under another name | The verdict of `OP_INSTALL_READY` is read from the eleven gate bytes it writes, in the order `GATES` names them, and is never ready for a release a jury withdrew | `userland/capsule_market/src/install_ready/row.rs` | `userland/market_proofs/src/readiness_tests/row.rs`, over every flag, every bond code and both withdrawn states |
| A release a jury found does not rebuild is still installed | Its refuted claim withdraws it: `INSTALL_READY`, which the kernel asks before every install, answers not ready once the market has read the claim | `userland/capsule_market/src/install_ready/withdrawn.rs`, `userland/capsule_market/src/work/rebuilt_read.rs` | `userland/market_proofs/src/work/tests/rebuilt_claim.rs`, `userland/market_proofs/src/work/tests/rebuilt_release.rs` |
| A purchase sent to a chain other than the one the listing is sold on | The store names the chain of the listing, and the wallet refuses another | `userland/capsule_app_store/src/store/purchase_names.rs`, `userland/capsule_wallet_nonos/src/wallet/state/network.rs` | `userland/market_proofs/src/store_suite/purchase_chain.rs`, `userland/wallet_proofs/src/order_tests/network.rs` |
| A publish document made to panic the reader, or passed off for another receipt or key | Read whole or refused: its cap, magic and version, nothing past the carried point; it passes only signed by the key it carries, under the qualified name of that key; step 7 holds it to the head of its own receipt | `userland/nsh_attest/src/publish/`, `userland/nonos_receipt_check/src/steps/quote_publish.rs` | `userland/nsh_attest_proofs/src/tests/publish_parse.rs`, `publish_one_byte.rs`, `publish_signer.rs`, `userland/nonos_receipt_check/tests/publish.rs`; one hour of fuzz, corpus in `userland/nsh_attest_proofs/fuzz/corpus/attest_publish` |
| A listing file from another machine made to panic the reader, or signed by a key other than the one it names | One entry named `community.NAME` for the app asked, its publisher the operator key, no release validated by the operator; the index and its release both verify under that key, or there is no listing | `userland/nonos_dev_release_check/src/listed.rs` | `userland/nonos_dev_release_check/tests/listed.rs`; one hour of fuzz, corpus in `userland/nonos_dev_release_check/fuzz/corpus/listed` |
| A forged or withdrawn registry row offered for a followed listing | Settle LISTING rows are hints: a release is fetched only once its view 40 row, proven from storage, holds the same release hash and is live | `userland/capsule_market/src/follow/plan.rs` | `userland/market_proofs/src/follow/tests/plan.rs` |
| Bytes served at the uri of a followed release that are not that release, or a release its listing key did not sign | Taken only when the decoded release gives the proven release hash and release id, then only when the listing key signed it and it claims no validation | `userland/capsule_market/src/follow/take.rs`, `userland/capsule_market/src/store/state/follow.rs` | `userland/market_proofs/src/follow/tests/take.rs`, `userland/market_proofs/src/local_publish_tests/follow.rs` |
| A frame between the Marketplace window and the Terminal made to panic either side, or read as the answer to another request | Each frame is read whole or refused: its op, a zero u16, the length it names and nothing past it; an answer reads only under the sequence of its own request, and a refusal only as UTF-8 within 240 bytes | `userland/nonos_terminal_start/src/wire.rs`, `userland/nonos_terminal_start/src/release.rs` | `userland/nonos_terminal_start/tests/`; one hour of fuzz, corpus in `userland/nonos_terminal_start/fuzz/corpus/frames` |

## Trusting a developer key

| Attack | Stopped by | Where | Proof |
|---|---|---|---|
| An app tells the market to trust a key | `OP_TRUST_LOCAL` is taken only from the pid of `desktop_shell`; others get `E_PERM` | `userland/capsule_market/src/server/handlers/trust_local.rs` | `userland/market_proofs/src/local_publish_tests/trust.rs`; on a booted image, `market-escape` of the self-test asks it and the four other shell and City operations as an app ([self-test.md](self-test.md)) |
| An app other than the Marketplace raises the trust prompt | `OP_ASK_TRUST_KEY` only from an `app.store` pid | `userland/capsule_desktop_shell/src/server/handlers/trust_key/` | `userland/shell_trusted_proofs/src/trust_ask_tests.rs` |
| A key press, or a click as the prompt opens, approves it | Only a click, and only 600 ms after it rose | `userland/capsule_desktop_shell/src/state/ctx/consent_guard.rs` | `userland/shell_trusted_proofs/src/trust_prompt_tests.rs` |
| A key id cut so two keys look alike | Trust is held while the panel cuts the id; the id is spelt as the card spells it | `userland/capsule_desktop_shell/src/render/trust_prompt.rs` | same |
| A developer key lost or stolen keeps vouching for its apps | `t` in the Marketplace raises "Stop trusting this developer key?"; Stop trusting sends `OP_UNTRUST_LOCAL`, taken only from `desktop_shell`, and every local index of the key is unvouched and not installed | `userland/capsule_market/src/store/state/trust.rs`, `userland/capsule_market/src/server/handlers/untrust_local.rs` | `userland/market_proofs/src/local_publish_tests/untrust.rs`, `userland/shell_trusted_proofs/src/untrust_ask_tests.rs` |

## Reviews

A review is an NRV1 record (abi/review.md): stars and words about one
release, signed by the review key of the machine that wrote it.

| Attack | Stopped by | Where | Proof |
|---|---|---|---|
| A forged or altered review | Ed25519 over a domain of its own; every field read strictly, nothing left over; the framing accepts exactly one byte string per record read | `userland/nonos_review/src/frame.rs`, `userland/nonos_review/src/read.rs` | `userland/nonos_review/tests/review/`; one hour of fuzz, corpus in `userland/nonos_review/fuzz/corpus/nrv1`; Lean `formal/Formal/Review/Frame.lean` (`frame_spec`, `frame_of`, `frame_inj`, `frame_len`), tied to `frame.rs` by `formal/scripts/review_diff.sh` |
| Words that hide or reorder text (bidi, zero width, tag characters, piled marks) | Refused by the reader, and by the shell before its prompt | `userland/nonos_review/src/words.rs`, `userland/nonos_review/src/hidden.rs` | `userland/nonos_review/tests/review/text.rs`, `userland/shell_trusted_proofs/src/review_ask_tests.rs` |
| A review lost or kept twice on its way between two machines | Each review goes to each peer once an hour; the other machine keeps one per key and app | `userland/city_agora/src/carry.rs`, `userland/capsule_market/src/reviews/book.rs` | `userland/market_proofs/src/review_book_tests/two_machines.rs` |
| A review of one release shown as a review of another | It names the package; the card marks one of another release | `userland/capsule_app_store/src/store/reviews.rs` | `userland/market_proofs/src/store_suite/reviews.rs` |
| A review of an app the market does not list | Not kept, `E_NODATA` | `userland/capsule_market/src/reviews/book.rs` | `userland/market_proofs/src/review_book_tests/listed.rs` |
| The same review sent again, or an older one in place of a newer | One per key and app, replaced only by one written later | same | `userland/market_proofs/src/review_book_tests/book.rs` |
| One peer floods the market | The City takes 32 an hour from one address | `userland/city_agora/src/bound.rs` | `userland/city_agora/tests/reviews.rs`; Lean `formal/Formal/Agora/Bound.lean` (`window_peer`, `fresh_peer`), tied to `bound.rs` by `formal/scripts/bound_diff.sh` |
| Many made-up addresses flood it | The City takes 256 an hour from all; the market keeps 40 an app and 512 in all, oldest out first | same, and `userland/capsule_market/src/reviews/book.rs` | same, and `userland/market_proofs/src/review_book_tests/limits.rs`; Lean `window_all`, `fresh_all` in the same file |
| A flood pushes out the reviews written here | They are kept apart, 128 apps | `userland/capsule_market/src/reviews/mine.rs` | `userland/market_proofs/src/review_book_tests/mine.rs` |
| Two byte strings read as one Agora frame | A frame with a reserved bit set is a later version and refused; each frame read writes back to its own bytes | `userland/city_agora/src/decode.rs` | `userland/city_agora/tests/frames.rs`; one hour of fuzz, corpus in `userland/city_agora/fuzz/corpus/ncty` |
| A peer grows the memory of the City with visit refusals | A refusal is kept only for a visit open here, and once | `userland/city_agora/src/inbound.rs` | `userland/city_agora/tests/refusals.rs`; one hour of fuzz of any batch, corpus in `userland/city_agora/fuzz/corpus/inbound` |
| A review frame pushes real peers out of the peer list | A review never adds a peer | `userland/city_agora/src/inbound.rs` | `userland/city_agora/tests/reviews.rs` |
| An app writes a review the person did not | `OP_WRITE_REVIEW` only from `desktop_shell`; the shell raises its prompt only for an `app.store` pid; only a click on Post sends | `userland/capsule_market/src/server/handlers/write_review.rs`, `userland/capsule_desktop_shell/src/server/handlers/review_ask/` | `userland/shell_trusted_proofs/src/review_ask_tests.rs` |
| The window shows one review and Enter posts another | The draft takes every key and no click while open; the prompt shows exactly the words that are signed | `userland/capsule_app_store/src/store/draft.rs`, `userland/capsule_app_store/src/store/event_click.rs` | `userland/market_proofs/src/store_suite/review_draft.rs` |
| A review for an app not installed here | The store holds `AppInstall` and opens a draft only for an app the kernel reports installed; the shell raises the prompt only for `app.store`; the market takes the post only from the shell and holds no right to ask the kernel itself | `userland/capsule_app_store/src/store/review_send.rs`, `userland/capsule_desktop_shell/src/server/handlers/review_ask/ask.rs`, `userland/capsule_market/src/server/handlers/write_review.rs` | `python3 scripts/cap_audit.py --strict` (a market call outside its caps fails it); shown on a booted image (B5) |
| Another machine makes the receipt of a review | The receipt is keyed by a secret drawn from the seed of the review key | `userland/capsule_market/src/reviews/writer.rs` | `userland/market_proofs/src/review_book_tests/writer.rs` |
| An answer of the market read as other bytes than it was written (reviews, a share page or ask, a rebuild word) | Each reader takes exactly what the writer writes and nothing over | `userland/market_proto/src/reviews.rs`, `userland/market_proto/src/share.rs`, `userland/market_proto/src/rebuilt.rs` | `userland/market_proto/src/reviews_tests.rs`, `userland/market_proto/src/rebuilt_tests.rs`; one hour of fuzz, corpus in `userland/market_proto/fuzz/corpus/catalogue` |
| A settle reply or request read as other bytes than it was written (a quote, a page, a purchase, a channel state, a read) | Each reader takes exactly what the writer writes and nothing over | `userland/settle_proto/src/` | `userland/settle_proto/tests/`; one hour of fuzz, corpus in `userland/settle_proto/fuzz/corpus/replies` |
| A catalogue, listing or release with two byte forms (an unknown validation status read as Unknown) | A status, kind or mode this build does not know is refused; each document read writes back to its own bytes | `userland/marketplace_abi/src/codec/` | `userland/market_proofs/src/abi_v3/document.rs`; one hour of fuzz, corpus in `userland/marketplace_abi/fuzz/corpus/documents` |
| A meter file read as other bytes than it was written (the state, the orders, what is owned, a kept escrow offer) | Each reader takes the exact length, refuses any byte past the rows it counts, and writes back to its own bytes | `userland/nonos_nox_meter/src/persist/`, `userland/nonos_nox_meter/src/orders/`, `userland/nonos_nox_meter/src/buy/`, `userland/nonos_nox_meter/src/escrow/kept.rs` | `userland/nonos_nox_meter/tests/`; one hour of fuzz, corpus in `userland/nonos_nox_meter/fuzz/corpus/state` |
| An escrow record from a seller or an agent made to panic the buyer or to read as another (the offer, the pin, the proof of work field, the sealed answer, a vault wrap, the delivery, a dispute) | Each reader takes the exact length and refuses the rest; the answer and the wrap open only under their own release, bounty and panel; the delivery refuses a wrong key and names the first bad chunk | `userland/nonos_nox_chunks/src/` | `userland/nonos_nox_chunks/tests/`; one hour of fuzz on `readers` and `escrow`, corpus in `userland/nonos_nox_chunks/fuzz/corpus/` |
| A review planted in the file of reviews written here, to be shared as this machine | Kept only if signed by the review key of this machine and naming a receipt made with its receipt key | `userland/capsule_market/src/reviews/mine.rs` | `userland/market_proofs/src/review_book_tests/mine_foreign.rs` |
| An app lists the reviews written here | `OP_SHARE_REVIEWS` only from the City | `userland/capsule_market/src/server/handlers/share_reviews.rs` | `userland/market_proofs/src/review_book_tests/share_gate.rs`, `userland/market_proofs/src/review_book_tests/status.rs` |

## Disk and crashes

| Fault | What happens | Where | Proof |
|---|---|---|---|
| A crash while a review file is written | Written to a side file, then renamed: the old file or the new, never half | `userland/capsule_market/src/reviews/disk.rs` | `userland/market_proofs/src/review_book_tests/disk.rs` |
| A review file that does not read | Set aside to `.bad`; nothing is saved if it cannot be set aside; a record bent on the disk is left out and said | same | `userland/market_proofs/src/review_book_tests/file.rs` |
| The disk refuses a review written here | Nothing is kept; the answer is `EIO` and the toast says the disk did not keep it | `userland/capsule_market/src/server/handlers/write_review.rs` | `userland/market_proofs/src/review_book_tests/mine.rs` |
| A new review key does not reach the disk | It is taken back and nothing is signed with it | `userland/capsule_market/src/reviews/disk.rs` | `userland/market_proofs/src/review_book_tests/disk.rs` |
| A kept key file is not 32 bytes | Set aside to `review.key.bad` before a new key is made; if it cannot be, nothing is written over it | same | same |

## What is not stopped

- A review is not anonymous. It names the key of its machine, so the
  reviews of one machine are linked to each other. The card and the
  prompt say so. Version 2 of the record, with a proof of an install that
  names no machine (E-7a), closes this.
- Anyone can make review keys for free. Within the hourly bounds of the
  City, reviews of made-up keys still take room in the market, oldest out
  first, and can lower the average shown. The card counts them and says
  they are not checked on this machine; the E-7a proof closes this too.
- A City passes on only reviews written on its own machine, so a review
  reaches the peers of its writer and no further.
- A visit refusal names no sender: a peer that knows the log id and the
  moment of an ask can end that visit, and the visitor asks again.
- A takedown waits on the chain: until the market has read the claim of
  a release, its install is not held back, and a refutation is seen within
  30 minutes of the last reading.
- A review over 916 bytes is not carried. The Marketplace writes at most
  280 characters.
