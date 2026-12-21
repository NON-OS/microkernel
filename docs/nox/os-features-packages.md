# OS features: package escrow and release publication

Features 6 and 7 of [OS features and their contracts](os-features.md): encrypted package escrow, and release publication and withdrawal.

## 6. Encrypted package escrow, chunk disputes and refunds

| | |
|---|---|
| Purpose | A package sold encrypted under a fresh key per buyer: the payee is paid only after revealing the key and a dispute window in which any chunk that does not decrypt to its listed hash refunds the buyer whole. |
| Called by | Kinds 9 to 12 and 18 and views 20 to 27 through the order flow of the wallet (`capsule_wallet_nonos/src/wallet/order/`) and the ORDER_STATUS and ORDER_DELIVERED of the meter (`userland/nonos_nox_meter`); terms, ids, chunk trees, ciphers, disputes and deposit addresses from `userland/nonos_nox_chunks`; the `Delivered` log read by the DELIVERED of settle_proto (`delivered_log.rs`); the domain "NONOS Escrow" ([NAME](../../nox/vyper/src/NoxChunkEscrow.vy#L66 "NONOS Escrow")) checked at the start of settle with `MAX_DELIVERY` and `DISPUTE_WINDOW` (`capsule_nox_settle/src/chain/check.rs`, `times.rs`). The `deliver(terms, key)` of the payee is not in the OS tables: it is the step of the seller (`nonos-mk escrow-serve` keeps the key for it). |
| Contract | `NoxChunkEscrow.vy` ([fund](../../nox/vyper/src/NoxChunkEscrow.vy#L238 "fund"), [fundFrom](../../nox/vyper/src/NoxChunkEscrow.vy#L258 "fundFrom"), [dispute](../../nox/vyper/src/NoxChunkEscrow.vy#L302 "dispute"), [release](../../nox/vyper/src/NoxChunkEscrow.vy#L332 "release"), [refund](../../nox/vyper/src/NoxChunkEscrow.vy#L353 "refund"), [withdrawCredit](../../nox/vyper/src/NoxChunkEscrow.vy#L393 "withdrawCredit")) with `escrow_chunk.vy`, `settle_ledger.vy`, `settle_pools.vy`, `fee_split.vy`, `nox_flow.vy`; each deposit address an EIP-1167 clone of `NoxDepositForwarder.vy`. |
| NOX flows | `fund` pulls the terms' amount from the caller, `fundFrom` from the CREATE2 deposit address of the order, exactly the amount; the ledger holds it under a cap. `release`, after the `deliver` of the payee and a 3-day window ([DISPUTE_WINDOW_S](../../nox/vyper/src/NoxChunkEscrow.vy#L63 "DISPUTE_WINDOW_S")), credits the payee the amount less the 10% fee ([FEE_DIVISOR](../../nox/vyper/src/fee_split.vy#L16 "FEE_DIVISOR")), split as on the settlement into the credit of the team and the pools of the escrow itself, both weighted to the payee. A proven bad chunk (`dispute`) or no delivery by the terms' deadline lets `refund` credit the whole amount, with no fee, to the address the terms commit to; `refund` also sweeps NOX left at the deposit address to that address. Every payout is a credit withdrawn by `withdrawCredit`. |
| Trust | The buyer checked the offer before funding (the chunk hashes make `chunkRoot`, the ciphertext makes `cipherRoot`). The key of the payee is fresh per order. The escrow neither locks nor slashes the bond of the payee, and checks `bondId` against nothing. |

Fixed at deployment: token, forwarder, team address, held-funds cap start
and ceiling. The money is `formal/Formal/Nox/Escrow*.lean` and
`Forwarder.lean`; where the contract goes beyond the model (the terms'
own deadline within `MAX_DELIVERY`, a disputed state before the refund,
the sweep, the pools' claims) is stated in
`nox/vyper/docs/specification-escrow.md`. The hash the OS pins for deposit
addresses (`forwarder_initcode_hash` in `nonos_nox_config/src/escrow.rs`, [escrow.rs](../../userland/nonos_nox_config/src/escrow.rs#L44 "forwarder_initcode_hash"))
must be the `FORWARDER_INITCODE_HASH()` of the escrow ([FORWARDER_INITCODE_HASH](../../nox/vyper/src/NoxChunkEscrow.vy#L122 "FORWARDER_INITCODE_HASH")): the Vyper clone initcode
has a 9-byte loader ([CLONE_LOADER](../../nox/vyper/src/NoxChunkEscrow.vy#L75 "CLONE_LOADER")), where `nonos_nox_chunks::clone_initcode_hash`
assumes the 10-byte one ([deposit.rs](../../userland/nonos_nox_chunks/src/deposit.rs#L31 "clone_initcode_hash")). The hash is generated, never typed in:
`nox/vyper/tools/escrow_pins.py` deploys the set with `deploy_plan` in a
local EVM from the devnet inputs of [`nox/vyper/tools/devnet.py`](../../nox/vyper/tools/devnet.py), reads
`FORWARDER_INITCODE_HASH()` and writes `nonos_nox_config/src/escrow_pins.rs`;
`--check` fails on any difference, in `nox-vyper.yml` ([nox-vyper.yml](../../.github/workflows/nox-vyper.yml#L67 "escrow_pins")) and in
`tests/test_escrow_pins.py`. Only the devnet (31337, a `devnet` build) has a
pinned hash ([escrow_pins.rs](../../userland/nonos_nox_config/src/escrow_pins.rs#L28 "devnet")). Mainnet and Sepolia have none until the set is deployed there,
so ORDER_NEW refuses every escrow order on them. The meter derives the
deposit address itself and keeps an order only when the escrow answers
the same address to `depositAddress(orderId)`, view 21, so a wrong
pinned hash refuses the order (`nonos_nox_meter/tests/orders/devnet_order.rs`,
against a devnet order the escrow funds through `fundFrom` in
`tests/test_escrow_pins.py`).

## 7. Release publication and withdrawal

| | |
|---|---|
| Purpose | Each release a publisher offers, the hash of its signed release document and the URI it is fetched from, so a machine finds new and withdrawn releases from the chain. |
| Called by | Kinds 6 and 7 (`capsule_wallet_nonos/src/wallet/intent/entry_publish.rs`, `entry_release.rs`), read back by view 40 (`landed_read.rs`, `landed.rs`); settle LISTING, op 11, which scans the `Published` and `Withdrawn` logs (`capsule_nox_settle/src/handlers/listing.rs`, `settle_proto/src/registry_log.rs`, `registry_current.rs`); the domain "NONOS Listing" ([NAME](../../nox/vyper/src/NoxListingRegistry.vy#L35 "NONOS Listing")), view 41, checked at the start of settle (`capsule_nox_settle/src/chain/check.rs`). |
| Contract | `NoxListingRegistry.vy`: `publish(bytes32,bytes32,bytes32,bytes32,bytes32,string)` 0x8a6b25dd ([publish](../../nox/vyper/src/NoxListingRegistry.vy#L100 "publish")), `withdraw(bytes32,bytes32)` 0x63615149 ([withdraw](../../nox/vyper/src/NoxListingRegistry.vy#L135 "withdraw")), `releaseOf(bytes32,bytes32)` 0xfb9006bf ([releaseOf](../../nox/vyper/src/NoxListingRegistry.vy#L154 "releaseOf")), `eip712Domain()`, `listingIdOf`; events `Published(bytes32,bytes32,bytes32,bytes32,string)` with listing id, release id and bond id indexed ([Published](../../nox/vyper/src/NoxListingRegistry.vy#L50 "Published")), and `Withdrawn(bytes32,bytes32)` ([Withdrawn](../../nox/vyper/src/NoxListingRegistry.vy#L58 "Withdrawn")). The listing id is recomputed as `keccak256(abi.encode(LISTING_TAG, publisherKey, appIdHash))` ([listingIdOf](../../nox/vyper/src/NoxListingRegistry.vy#L93 "LISTING_TAG")). |
| NOX flows | None. No approve names this contract as spender. |
| Trust | The contract cannot check the Ed25519 or ML-DSA-65 signature of the publisher. `bondId` is a `NoxMachineBond` machine id: `publish` requires the caller to be its operator and the machine active, and the first publish of a `(listingId, releaseId)` row binds the row to it. Only the operator of that machine, while it is active, publishes the row again (updating its hash and URI) or withdraws it; a withdrawal is final. Readers accept a row only when its `releaseHash` matches a document that publisher signed and its `bondId` is the machine that `NoxWorkSettlement.listingOf` records for the work listing the publisher-signed commerce block names. A commerce block in another settle mode names no machine, so no reader can tell such a row from one published first by another machine. |

No admin, no upgrade. Fixed at deployment: the machine bond. Constant:
`MAX_URI` ([MAX_URI](../../nox/vyper/src/NoxListingRegistry.vy#L34 "MAX_URI")), the `MAX_URL` of the OS ([form.rs](../../userland/settle_proto/src/fetch/form.rs#L33 "MAX_URL")). The registry is deployed after the chunk
escrow by `nox/vyper/tools/deploy_plan.py` and is no client of the bond.
On the work market the wallet offers the publish and withdraw of each
release where the ListingRegistry slot is deployed, and its anchors where
the ProofAnchor slot is too (`publisher/market.rs`). Its publish names as
`bondId` the bonded machine typed on the publish screen, and is built only
once `machineOf`, view 81, shows that machine active and operated by the
sending account (`intent/machine.rs`). That calldata is pinned in
`nox/vyper/tests/fixtures/wallet_publish.json` and sent on a mainnet fork
by `nox/vyper/tests/test_fork_wallet_publish.py`. On the Listing market
`bondId` is the `bond_id` of the commerce block,
`keccak256(abi.encode(BOND_TAG, payee, publisherKey))`
(`marketplace_abi/src/ids/derive.rs`), which this registry refuses unless
it is a machine id whose operator sends it. A machine that is no longer active can neither update
nor withdraw its rows; readers drop rows of an inactive bond with
`NoxMachineBond.isActive`. Specification and limits:
`nox/vyper/docs/specification-releases.md`, `nox/vyper/docs/threat-model.md`.
