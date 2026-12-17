# nonos_beacon_light

An Ethereum beacon light client for `no_std` capsules. It turns "an RPC
host said so" into "the sync committee signed it": settle checks storage
proofs ([`nonos_eth_proof`](../nonos_eth_proof)) against an execution state
root, and this crate is where that root can come from without trusting a
host. No syscalls; it reads bytes the caller fetched.

## What it checks

- `Store::bootstrap(root, bootstrap)`: the beacon header must hash to a
  block root the caller already trusts, and its sync committee must reach
  the state root of that header through its branch
  ([`src/store.rs`](src/store.rs)).
- `Store::apply(update)`: an update moves the store only when at least
  two thirds of the committee of its signature period signed it (`QUORUM`,
  342 of 512, [`src/bls.rs`](src/bls.rs)), the finalized header reaches
  the attested state through its branch, and the finalized header is newer
  than the one held, or at the same slot when the update brings the next
  committee the store lacks. The next committee is taken only from an update whose
  attested and finalized headers share a period, and the committee rotates
  only when a finalized header enters the next period.
- `Store::attested(update)`: the attested header of a signed update, the
  head settle reads at, refused when older than the finalized header held.
- Every header carries its execution header, which must reach the beacon
  body root through its branch, so the execution state root and block
  number come out signed ([`src/header.rs`](src/header.rs)).
- The signing root binds the mainnet genesis validators root and the fork
  version of the signature slot ([`src/domain.rs`](src/domain.rs)). BLS is
  zkcrypto `bls12_381`: keys must decode to points of the group and not the
  identity, and the message is hashed to G2 with the Ethereum proof of
  possession tag.

## What it still trusts

- The checkpoint root the image pins. A light client that starts from a
  root an attacker chose follows the attacker.
- Two thirds of the sync committee, 512 validators the chain draws each
  period of about 27 hours. This is the trust every Ethereum light client
  takes.
- A beacon node can withhold answers: the store then stands still.
- An update signed earlier in the same period stays valid, so a node can
  send a stale head that is still no older than the finalized one held.
  Holding the execution timestamp to a clock is left to the caller.
- Forks from Electra on only. A later fork signs with a version the table
  does not hold, so its headers fail until the table and the generalized
  indices ([`src/gindex.rs`](src/gindex.rs)) learn it.

## Input

The JSON of the standard beacon API, version `electra` or `fulu`:
`/eth/v1/beacon/light_client/bootstrap/{root}`, `updates` and
`finality_update`. Keys are matched only among the members of the object
asked and a key named twice is refused, as are strings with an escape,
quantities past their type, and branches or committees of the wrong length
([`src/json.rs`](src/json.rs), [`src/parse/`](src/parse)).

## Tests

`cargo test` runs on mainnet data in [`tests/fixtures/`](tests/fixtures):
a bootstrap at the first slot of period 1937, the updates of periods 1937
to 1939, a finality update signed in period 1939, and a bootstrap at the finalized
slot of the first update. The store walks two
committee rotations from the checkpoint to a head whose execution block is
26651427 ([`tests/walk.rs`](tests/walk.rs)). Each change a node could make
to a signed update is refused ([`tests/forged.rs`](tests/forged.rs)), and
each malformed answer is refused ([`tests/parse.rs`](tests/parse.rs)).

Fuzz: `cargo fuzz run beacon_json` in `fuzz/` feeds any bytes to the three
readers; see [`fuzz/README.md`](fuzz/README.md). The corpus is kept in
`fuzz/corpus/beacon_json`.
