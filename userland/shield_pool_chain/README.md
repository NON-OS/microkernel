# shield_pool_chain

The depth 26 shielded pool (NON-OS/shielded-pool, core at
146af890e6f1b697993052f390c164a24db68b7d, the commit `shield_pool_proofs`
holds to its vectors) as the chain shows it.

The pool emits two events. `Pay(index, cm, payment)` queues a public payment:
`payment` is the keccak-256 of the payment ciphertext the `pay` call carries.
`Transfer(index, record)` settles a record: `record` is the keccak-256 of the
record the `settle` call carries. The core scans the calls, not the logs, so
each call is read here with its log and checked against it:

- `paid(log, input)`: a `Pay` log and its `pay` call, with or without a
  permit, into `Event::Paid` (queue index, commitment, asset, ciphertext).
- `settled(log, input)`: a `Transfer` log and its `settle` call into
  `Event::Settled` (the record and the queue indices it inserts), or the
  EntryPoint v0.7 `handleOps` call of an ERC-4337 withdrawal: the record
  and idx come from the signature field of the operation whose record is
  the logged one; every operation of the bundle must be well formed.

A log of another event or shape, a call of another function, an offset or
length out of range, or a byte string whose hash is not the logged one is
refused (`Refused`), before the core sees it. Nothing here opens a
connection; the chain reads that feed it belong to the shield capsule.

Tests: `cargo test` (`tests/events.rs`, `tests/withdrawal.rs`), on calls encoded by the core itself
`account::abi`.
