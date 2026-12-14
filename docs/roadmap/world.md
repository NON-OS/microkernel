# The world: published listings carried over Nym

Built on the open world of the City ([city.md](city.md), rows W3) and on the
listings of the marketplace ([nox-agora.md](nox-agora.md)).

Status: the record crate is built ([`userland/world_record`](../../userland/world_record/README.md): records, verification, store rules and reconciliation, with host tests and fuzz targets); no capsule uses it yet, and the capsule `net.world` is not built.

A program published on one NØNOS machine appears on the public map of every
other machine that reaches the mesh, with no server run by NØNOS or by any
publisher. Machines carry the listings of other machines over Nym. Each machine keeps
what it has fetched, checks every record against its signature, and draws the
districts of other machines from them. The Nym directory, gateways and
mixnodes are the transport. Tor onion services are a second transport for
the same records.

## Who takes part

- **A publisher** is a machine with a NOX bond (`NoxMachineBond`) that has
  published at least one listing. It keeps one stable Nym identity, its keys
  sealed in the vault, so other machines can reach it after it restarts.
  The publish screen says that a stable identity links every listing of the
  machine to one Nym address.
- **A visitor** is any other machine. It keeps a fresh Nym identity each
  boot, as `net.nym` does today, and only pulls: it sends no HELLO, holds no
  inbox for others, and is in no machine peer book.

## Records

All three records are in one `no_std` crate, `world_record`, with bounded
decoding, verification and fuzz targets. Each record is signed by its
key of the publisher, an ed25519 and an ML-DSA-65 key, both required, as a
marketplace release is.

| Record | Fields | Lifetime |
|---|---|---|
| HELLO | publisher key, `machineId`, Nym address (96 bytes, `net.nym` `OP_ADDRESS`), `seq`, expiry | at most 24 hours |
| LISTING | the schema-3 marketplace listing as it is today, the receipt of the build, the shape of the building (at most 4 KiB), `seq`, expiry | at most 30 days, renewed by a higher `seq` |
| TOMBSTONE | listing id, `seq` | until the expiry of the listing |

- The listing id is derived from the publisher key by `marketplace_abi`
  rule, so a listing cannot claim the id of another publisher.
- A higher `seq` replaces a lower one; an equal or lower `seq` is refused, so
  an old record cannot come back.
- A TOMBSTONE with a higher `seq` delists a listing. A listing under a
  tombstone, or past its expiry, is dropped and never forwarded.
- Every record fits the Nym 512 KiB message (`userland/capsule_net_nym`,
  reassembly cap); anything larger is refused before it is read.

## Admission

A record is taken only from a bonded publisher. Limits per Nym address do
not hold, since an address costs nothing to change, so every limit and every
count is per publisher key.

1. The record decodes within its bounds, and both signatures verify.
2. The listing id matches the publisher key, and `seq` is above the held one.
3. The receipt verifies against the release of the listing.
4. `NoxMachineBond.isActive(machineId)` is true. The machine reads it with
   `eth_call` through the chain read of the wallet, over Nym, from the
   fixed RPC hosts of the wallet (`ethereum-rpc.publicnode.com`,
   `mainnet.gateway.tenderly.co`, `rpc.mevblocker.io`; those of Sepolia for test
   images; `userland/capsule_wallet_nonos/src/wallet/chain.rs`). The answer is
   cached for one hour per `machineId`.

A record that fails any step is refused and logged with the step. A peer that
sends a forged record, one whose signature or receipt fails, is not asked
again for one hour.

## Exchange

- **On publish**, the publisher sends the new LISTING or TOMBSTONE to every
  publisher in its peer book. Each forwards it once to its own peer book.
- **Reconciliation** runs every 5 minutes with 3 publishers from the peer
  book, picked at random. It is range-based: the 32-byte listing ids are
  split into 16 buckets by their first 4 bits, and each side sends one hash
  per bucket, BLAKE3 over the sorted `(id, seq)` pairs of the bucket. Only the
  buckets that differ are split again by the next 4 bits, until a bucket
  holds at most 32 pairs, which are then sent whole. For 10,000 listings
  that differ in a few, each round is about 600 bytes and the exchange ends
  in four rounds, against 400 KB for a flat digest. Replies come back on
  `net.nym` reply blocks.
- **The peer book** holds the HELLOs of the publishers whose listings are
  held, a seed set of stable publisher HELLOs signed into the
  store of the release, and HELLOs the user enters as a code. A HELLO past its expiry is
  dropped.

## Limits

| Limit | Value |
|---|---|
| messages taken per publisher key | 30 a minute |
| bytes taken per publisher key | 2 MiB a minute |
| listings per publisher key | 64 |
| updates per listing | 1 a minute |
| store | 64 MiB; districts least recently visited are dropped first; the listings of the machine itself and installed programs are kept |

## What a visitor fetches

A district is drawn from the listings held for its publisher. Anything more,
such as screenshots or the detail of a building, is named in a held listing by
its BLAKE3 hash. It is fetched from any machine that holds it and checked
against the hash before it is used. A visitor fetches nothing that its
publisher did not sign.

## Code

| Part | Place |
|---|---|
| records, decode, verify | `userland/world_record` (`no_std`) |
| store, peer book, exchange | a capsule `net.world`, over `net.nym` |
| proofs | `userland/world_record/fuzz`: fuzz targets for decode, verify and reconciliation; `userland/world_record/tests/converge.rs`: a property test that two stores which exchange end with the same set |
| map | the City reads districts from `net.world` |

## Release gates

| Row | Gate |
|---|---|
| W3 | three booted machines over the Nym network, every other host blocked: one publishes, the other two draw its district within a minute, and each refuses a forged listing, a replayed lower `seq` and a listing under a tombstone |
