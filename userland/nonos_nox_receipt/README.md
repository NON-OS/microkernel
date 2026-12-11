# nonos_nox_receipt

`nonos_nox_receipt` decides whether an Ethereum transaction receipt proves a
NOX payment. `verify_payment` accepts a receipt only when the transaction
succeeded and its logs carry an ERC-20 `Transfer` emitted by the given token
from the buyer to the given payee for at least the price. Neither address is
in this crate: the payee comes from the signed listing and the token from
`nonos_nox_config`. NOX takes a fee on transfer, so the amount checked is the
one logged as arriving. The scan reads only the fields that decision needs and never
allocates, so a truncated or hostile receipt fails closed.

`verify_purchase` proves a paid install on NoxWorkSettlement
(`abi/NOX_WORK_V1.md`). There, the NOX of the buyer goes to the settlement, not
to the creator, so the proof is the `Purchased` event of the settlement for
that listing at no less than its price. Each word of the event is read
strictly. The result names the order, the buyer, the price, and whether
the funds are still held in escrow.

It is a `no_std` library with no capsule, service or capability word. Its one
user in this tree is `nonos_nox_broker`, and no capsule links either crate
yet. The wallet and NOX are described in
[docs/handbook/apps/wallet.md](../../docs/handbook/apps/wallet.md).

## Tests

15 host tests in `src/tests/` and three Kani harnesses in
`src/kani_proofs.rs`. Four tests check purchases against
`src/tests/fixtures/devnet_buy.json`. That is the receipt a local anvil
fork of mainnet returned for a buy against the Solidity reference in
`nox/package/contracts`, saved verbatim. That reference is never deployed,
and the devnet scripts that produced the receipt are no longer in the
tree; the deployable Vyper set is planned by
`nox/vyper/tools/deploy_plan.py`.

```sh
cd userland/nonos_nox_receipt
cargo test --release
```

No CI job names this crate.
