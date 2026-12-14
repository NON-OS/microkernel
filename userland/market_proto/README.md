# nonos_market_proto

The wire format of the `market.index` service, from the client side: how a
request is framed, which replies are believed, and how each reply body reads.
The marketplace window, the Terminal `market` command, the City, payment and
wallet capsules use it, and `capsule_market` takes its header constants and op
numbers from it, so client and server cannot drift apart
([`Cargo.toml`](Cargo.toml)). It is `no_std` with `alloc` and makes no
syscalls; every reader bounds each length by the bytes that arrived and
returns `None` rather than panicking ([`src/lib.rs:17`](src/lib.rs#L17 "market")).

## What it holds

| Module | Role |
|---|---|
| [`header`](src/header.rs#L29 "MAGIC") | the 20-byte header: magic `NMKT`, version 1, op, flags, request id, payload length |
| [`reply`](src/reply.rs#L29 "ReplyError") | a reply is read only when it is the market magic and version, answers this op and request id, and carries its whole payload |
| [`request`](src/request.rs#L26 "request"), [`body`](src/body.rs#L24 "listing_body") | framing a request and its body |
| [`ops`](src/ops.rs#L19 "OP_LOAD_INDEX"), [`status`](src/status.rs#L20 "SERVICE") | the op numbers, the service name and the statuses |
| [`listing`](src/listing.rs#L25 "Entry"), [`app`](src/app.rs#L26 "App"), [`app_ids`](src/app_ids.rs#L28 "AppIds"), [`logo`](src/logo.rs#L25 "LOGO_MAX") | the catalogue, one listing, the ids a purchase needs, and the logo raster |
| [`release`](src/release.rs#L28 "Release"), [`release_anchors`](src/release_anchors.rs#L28 "MAX_PROOF_ANCHORS"), [`release_escrow`](src/release_escrow.rs#L29 "ReleaseEscrow") | a release, its proof anchors, and the escrow fields |
| [`commerce`](src/commerce.rs#L30 "COMMERCE_MATCHES"), [`readiness`](src/readiness.rs#L24 "GATES"), [`bond_code`](src/bond_code.rs#L24 "BondCode"), [`rebuilt`](src/rebuilt.rs#L25 "Rebuilt") | what a listing sells, its install gates, the bond code and the rebuild verdict |
| [`reviews`](src/reviews.rs#L27 "reviews_body"), [`write_review`](src/write_review.rs#L26 "write_review_body"), [`share`](src/share.rs#L26 "share_ask") | review records, writing one, and sharing them for the City |
| [`linux_policy`](src/linux_policy/mod.rs#L31 "body") | the box a Linux release is sold with |
| [`install`](src/install.rs#L23 "Stage"), [`reason`](src/reason/mod.rs#L25 "exits") | install stages, and why an install stopped with whether a retry could help |
| [`key_id`](src/key_id.rs#L25 "GROUP") | the developer key id: BLAKE3-256 of the Ed25519 key, hex in groups of four |

## What its tests prove

| Property | Cite |
|---|---|
| A length one past its `u32` is refused, not saturated | [bytes](src/bytes.rs#L34 "a_length_one_past_its_u32_is_refused_not_saturated") |
| The purchase ids are read from the whole reply, nothing past the release count | [app ids](src/app_ids_tests.rs#L42 "the_id_name_and_publisher_key_are_read_from_the_whole_reply") |
| An `OP_INSTALL_READY` reply one byte short or past is refused | [readiness](src/readiness_tests.rs#L33 "a_readiness_with_bytes_past_its_bond_code_is_refused") |
| Reviews, review writes and shares read back as written; a cut, pad or wrong count is refused | [reviews](src/reviews_tests.rs#L30 "an_answer_reads_back_as_written"), [share](src/share_tests.rs#L22 "the_ask_is_an_index_and_nothing_else") |
| Each Linux policy kind reads back exactly; a byte short or past is no reply | [linux policy](src/linux_policy/tests.rs#L36 "every_kind_reads_back_as_written_with_its_release_s_hash") |
| Each rebuild answer reads back, and nothing else does | [rebuilt](src/rebuilt_tests.rs#L19 "each_answer_reads_back_and_nothing_else_does") |

The fuzz targets `catalogue` and `linux_policy` run every reader over any
bytes ([`fuzz/fuzz_targets/catalogue.rs`](fuzz/fuzz_targets/catalogue.rs)).
`market_proofs` tests the market capsule against these readers.

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/market_proto/Cargo.toml
```

Run on 2026-12-14: 18 tests passed, 0 failed.

## Limits

It frames and reads bytes only: it holds no signature check and no chain
call. No Agora contract is deployed, and the NOX contracts are unaudited. See
the [market pages](../../docs/market/README.md).
