# city_agora

The Agora: how one city meets another over Nym, with no accounts and no
servers. `no_std` with `alloc`.

- `Address`: the Nym address of a city, 96 bytes: identity key, encryption key
  and gateway.
  - It is passed between people as 192 hex digits, and spaces and line
    breaks are ignored when read.
  - A peer is known only by the SHA-256 of its address.
- `Frame`, `decode`: `NCTY` v1, little-endian. A 12-byte head holds the
  magic, the version, the kind and a request id. One frame fits one
  net.nym payload (1024 bytes). The kinds:
  - `Hello`: the sender address, log id, record count and name.
  - `VisitAsk`: the sender address, a log id and an offset.
  - `VisitPart`: log bytes from an offset, with the total length of the log.
  - `VisitRefused`: the user keeps the log closed.
  - `Message`: the sender address and UTF-8 text.
  - `Review`: the sender address and an NRV1 review written on its machine
    (abi/review.md), at most `RECORD_MAX` bytes.

  A frame a peer must answer carries the address of the sender, the only way
  back. What would not fit one payload is refused before it is sent.
- `answer`: the answer of the host to an ask, at most `PARTS_PER_ASK` parts, or
  a refusal when the log is closed.
- `Visit`: the side of the visitor.
  - Parts are laid in order, and up to `HELD_MAX` that arrive early are
    held.
  - The bytes are checked as they grow with `nonos_eventlog::Checker`.
  - Only what the seals of the visited log prove is offered to be drawn.

- `Agora`: what a city keeps of the Agora.
  - It holds the peers heard from (at most `PEERS_MAX`), the visits made
    and whether the user lets others visit.
  - `hello`, `visit` and `say` return frames to send.
  - `on_message` handles one delivered message. It remembers greetings,
    answers asks or refuses them as the user decided, lays parts and asks
    for the next run, and keeps refusals.
  - A visit served, a visit completed and a message sent or heard become
    `Note`s, records for the log of the city.
- `carry`: reviews between cities. `Agora::share` sends each review written
  here to each peer once, `SENDS_PER_SHARE` frames at a time, and all
  again each hour. `Carry::take` takes `PER_PEER` reviews an hour from one
  address and `PER_WINDOW` from all, so no peer and no crowd of made-up
  addresses floods the market; a review never adds a peer to the list.
- `nymwire`: the net.nym IPC wire as a city speaks it: the request header,
  a reply read back, and `Joiner`, which puts batched records back into
  whole messages across reads.

Tests:
- `tests/frames.rs`: every kind, the payload bound, the refusals, and
  addresses in hex.
- `tests/agora.rs`: two cities over a mixnet that scrambles the order.
  They greet. One visits the other and ends holding its log, proven by its
  seals, and both record the visit. A message is recorded on both sides
  under one digest. A closed city refuses.
- `tests/nymwire.rs`: the IPC header, and records joined and dropped.
- `tests/reviews.rs`: the review frame, the hourly shares of one peer and
  of all, a review that meets no one, each review to each peer once.
- `tests/visit.rs`: logs rebuilt byte for byte from scrambled deliveries;
  an unsealed tail held but not drawn; closed logs, changed bytes and stray
  parts.
