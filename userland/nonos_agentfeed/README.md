# nonos_agentfeed

The agent feed of NEVL v1: each record kind the agent loop writes into its
event log as it works, its encoder and its decoder, so the loop that writes
the records and the city that draws them share one layout. The kinds and
their fields are those of [`abi/event_log_agents.md`](../../abi/event_log_agents.md)
and its `.toml` table ([`src/lib.rs:17`](src/lib.rs#L17 "NEVL")). It is
`no_std` with `alloc` and has no dependencies ([`Cargo.toml`](Cargo.toml)).
`agent_forge` writes with it and `nonos_city` reads with it.

## What it holds

| Module | Role |
|---|---|
| [`Feed`](src/feed.rs#L24 "Feed") | one record: `agent`, `plan`, `attempt`, `tokens`, `writing`, `landed`, `review`, `spend`, `agent_refused`, `plan_task` and the kinds after them |
| [`Feed::body`](src/feed_body.rs#L26 "body") | writes the body: fields in table order, little-endian, no padding |
| [`Body`](src/body.rs#L22 "MAX_TEXT") | the writer; a text is a `u16` length and at most 1024 bytes of UTF-8, cut on a character |
| [`read_feed`](src/feed_read.rs#L31 "read_feed") | reads a body back; `None` for a kind that is not the feed |
| [`Reader`](src/reader.rs#L27 "Reader") | reads field by field, refusing a cut body, a closed value outside its set, and a text too long or not UTF-8 |

`read_feed` refuses a body cut short, one with bytes left over, a flag that
is not 0 or 1, a closed value outside its set, or text that is not UTF-8 or
is too long ([`src/feed_read.rs`](src/feed_read.rs#L31 "read_feed")).

## Run it

The crate has no tests of its own: `cargo test` on it ran 0 tests on
2026-12-14. Its proofs are in [`agent_forge_proofs`](../agent_forge_proofs/README.md):
every kind round-trips at the number and size of the table
([feed](../agent_forge_proofs/src/tests/feed_tests.rs#L95 "every_kind_round_trips_at_the_tables_number_and_size")),
and a bad body is refused while other kinds are not taken as the feed
([refusal](../agent_forge_proofs/src/tests/feed_refusal_tests.rs#L24 "a_bad_body_is_refused_and_other_kinds_are_not_the_feeds")).
Those were not run here.

## Limits

It lays out and reads bytes only: it does not write the NEVL log, seal it,
or decide what the agent loop records.
