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
  - `VisitRefused`: the owner keeps the log closed.
  - `Message`: the sender address and UTF-8 text.

  A frame a peer must answer carries the address of the sender, the only way
  back. What would not fit one payload is refused before it is sent.
- `answer`: the answer of the host to an ask, at most `PARTS_PER_ASK` parts, or
  a refusal when the log is closed.
- `Visit`: the side of the visitor.
  - Parts are laid in order, and up to `HELD_MAX` that arrive early are
    held.
  - The bytes are checked as they grow with `nonos_eventlog::Checker`.
  - Only what the seals of the visited log prove is offered to be drawn.

Tests:
- `tests/frames.rs`: every kind, the payload bound, the refusals, and
  addresses in hex.
- `tests/visit.rs`: logs rebuilt byte for byte from scrambled deliveries;
  an unsealed tail held but not drawn; closed logs, changed bytes and stray
  parts.
