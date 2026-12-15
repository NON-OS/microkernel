# shield_pool_chain

The depth 26 shielded pool (NON-OS/shielded-pool, core at
cbbec04daee65275134fdd8813657434346b0a62, the commit `shield_pool_proofs`
holds to its vectors) as the chain shows it.

The pool emits two events, and each carries its bytes whole:
`Pay(index, cm, asset, payment)` queues a public payment with its 1186-byte
ciphertext, and `Transfer(index, record, idx)` settles a 1506-byte record
with the queue indices it inserts. A wallet reads the logs alone, so a call
made through another contract is read the same as a direct one:

- `paid(log)`: a `Pay` log into `Event::Paid` (queue index, commitment,
  asset, ciphertext).
- `settled(log)`: a `Transfer` log into `Event::Settled` (the record and at
  most four queue indices).
- `read(log)`: either, by the first topic.

A log of another event or shape, an offset or length out of range, a
payment or record of another size, or more than four indices is refused
(`Refused`) before the core sees it. Nothing here opens a connection; the
chain reads that feed it belong to `shield_pool_wallet` and the shield
capsule.

Tests: `cargo test` (`tests/events.rs`) on `tests/fixtures/events.json`,
the logs the pool test suite pins (`contracts/test/vectors/events.json`),
with one payment made through a forwarding contract.

Fuzz: `cargo fuzz run logs` in `fuzz/` feeds any topics and data to
`read`; a log that reads must be the one the pool emits for what was read.
The corpus is kept in `fuzz/corpus/logs`.
