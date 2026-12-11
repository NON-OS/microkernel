# nonos_nox_broker

The decision of the license broker, without the capsule around it. `issue` prices
the tool through `nonos_nox_license`, checks with `nonos_nox_receipt` that the
receipt pays the payee of the listing at least that price in the token, refuses a
funding transaction already redeemed, and returns the grant the buyer earned, one use
per price paid. It never signs: the capsule that would hold the Ed25519 key
signs the result.

The broker names no address. The caller passes a `PaidTo`: the payee from the
signed listing and the token from `nonos_nox_config`. A zero payee or token is
refused as `NoPayee`, since a transfer there is a burn.

Replay is blocked by a `SpentSet`, a ring of `SPENT_CAPACITY` (4096) funding
hashes the caller is expected to persist. When it fills, the oldest hash is
overwritten, so a transaction 4096 payments old could be redeemed again;
`record` reports the eviction. `issue` records a hash only on success, so a
failed attempt never burns a payment and a repeat never mints a second grant.

It is a `no_std` library with no capsule, service or capability word, and no
capsule links it yet: no broker capsule exists in this tree. The wallet and
NOX are described in
[docs/handbook/apps/wallet.md](../../docs/handbook/apps/wallet.md).

## Where it stands

No capsule links this crate, and none is planned for NOX. What it was for
is served elsewhere: a use paid as it happens is a meter voucher on a
NoxWorkSettlement channel (`nonos_nox_meter`, PAY), and a tool bought
once is a Work sale (nox/package/contracts/spec/INSTALL-GATE.md). The meter
holds no Ed25519 key and reads no NXL1 record. Whether to retire this
crate is the decision of the owner; until then it is kept building and tested.

## Tests

11 host tests in `src/tests/` and three Kani harnesses in
`src/kani_proofs.rs`.

```sh
cd userland/nonos_nox_broker
cargo test --release
```

No CI job names this crate.
