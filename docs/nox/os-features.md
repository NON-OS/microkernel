# OS features and their contracts

Each numbered piece below is a feature of the operating system that records
something or moves NOX on chain, with the contract in `nox/vyper/src` that
serves it. The token, the chain access of the OS, ABI differences and constants
are in [`os-contracts.md`](os-contracts.md).

## 1. Machine bond and publisher admission

| | |
|---|---|
| Purpose | One TPM, one machine, with NOX locked behind everything it signs. A machine must be bonded to sell, attest, claim bounties or sit on a jury, and a publisher listings are admitted to other machines' maps only while its bond is active. |
| Called by | Kinds 27 and 28 (`capsule_wallet_nonos/src/wallet/publish/work_flow.rs`, `src/wallet/intent/`), encoded in `userland/nonos_nox_work`; `machineIdOf`, view 87, read for the endorsement key hash before a quote is bound and after a registration is sent (`nonos_nox_work/src/machine.rs`, `intent/landed_read.rs`), since a not-genuine TPM verdict moves a key to a fresh id; `machineOf`, view 81, read back before listing; map admission by `isActive`, view 31; the TPM challenge by kind 32 and `challengeOf`, view 88 (`settle_proto/src/kinds_work.rs`); the bond records of the market feed (`settle_proto/src/market/bond.rs`). |
| Contract | `NoxMachineBond.vy` with `NoxQuoteCheck.vy`. |
| NOX flows | The caller of `register` pays at least the minimum bond into the bond contract. No fee is taken. A proven equivocation or contradiction, or a slash by the settlement, the registry or the TPM challenge on a verdict, takes the whole bond: half is credited to the prover, half is shared over active bond, or burned when none is active. A juror that does not keep its seat forfeits up to one seat lock to those that did. `withdrawBond` credits the bond `EXIT_DELAY` after `requestExit`. Every payout is a credit its holder withdraws. |
| Trust | No list admits machines: anyone may have a jury check that a machine runs in a genuine TPM (`NoxTpmChallenge.vy`), and one that does not loses its bond; a TPM signs only what the kernel measured; the genesis releases count for `GENESIS_PERIOD`; jury seats follow warmed bond, bounded by the cap. |

Fixed at deployment: token, settlement, jury, registry and quote
check addresses, the further clients, the TPM challenge, the genesis
releases, the minimum bond, the start of the cap and ceiling.

## 2. Paid installs and work listings

| | |
|---|---|
| Purpose | A bonded machine lists an application, skill pack or model pack; a buyer pays once and the OS installs it while the chain shows a paid order. |
| Called by | Kind 21 (`work_flow.rs`); the BUY and OWNED of the meter, kind 22 (`userland/capsule_payment`, `userland/nonos_nox_meter`); settle PURCHASED, op 13; the work gate of the market, views 80 and 82 (`capsule_market/src/work`); `verify_purchase` (`userland/nonos_nox_receipt`), which no crate outside its own calls yet. The flow is `nox/package/contracts/spec/INSTALL-GATE.md`. |
| Contract | `NoxWorkSettlement.vy`: `settle_listings.vy`, `settle_orders.vy`, `settle_pools.vy`. |
| NOX flows | On `list`, a stake of at least one seat lock is locked in the machine bond until delisting and every open order closes. On `buy`, the price moves from the buyer to the settlement and settles at once: the payout address is credited the price less the fee, and the fee is split into the team credit, the creator pool (weighted to the payout address) and the work pool. Pools are claimed per epoch. A free listing moves nothing. |
| Trust | The machine of the seller was active at listing and at purchase. The package is the same bytes for every buyer, so payment is the install gate, not encryption. A paid order has no refund call. |

Fixed at deployment: token, bond, jury, team address, held-funds cap start
and ceiling, jury fee. One purchase covers every release of a catalogue
entry, since the `contentHash` of the listing is the id of the entry. `delist` stops
new purchases; existing orders stand.

## 3. Pay-per-use channels

| | |
|---|---|
| Purpose | A prefunded channel from the meter to a payee, settled with signed cumulative vouchers: per call, per second, per byte. |
| Called by | The OPEN, TOPUP and DRAIN of the meter; settle SETTLE, op 10, and CHANNEL_STATE; the drain by the installer before a paid install (`userland/capsule_installer/README.md`); kinds 13 to 16, views 10 to 14. |
| Contract | `NoxWorkSettlement.vy`: `settle_channels.vy`, `settle_channel_views.vy`, `channel_vouchers.vy` (domain "NONOS Settlement", version 1). |
| NOX flows | The payer deposits on `open` and `topUp`. Each `settle` pays the excess of the cumulative total of a voucher over what is already settled, never above the deposit, less the fee, the payee weighted in the creator pool. After expiry plus `GRACE`, `close` credits the rest to the reclaim address. |
| Trust | The payer trusts the payee to serve while vouchers arrive; the payee trusts the deposit. A replayed or reordered voucher pays nothing. The OS has no payee side for vouchers. |

## 4. Escrowed orders, contests, bounties and juries

| | |
|---|---|
| Purpose | A purchase held until the buyer confirms or the window passes, with a contest judged by a jury; bounties whose hidden tests a jury re-runs; challenges to the claimed score of a listing. |
| Called by | Kinds 22 to 26 and 29 through the wallet; the market feed (`settle_proto/src/market/settle.rs`, `jury.rs`; `abi/market_feed.md`); `nonos_nox_work` (`claimBounty`, `buyEscrowed`). |
| Contract | `NoxWorkSettlement.vy` (`settle_orders.vy`, `settle_disputes.vy`, `settle_bounties.vy`, `settle_bounty_close.vy`) and `NoxJury.vy`. No listing `kind` value is defined for proof work. |
| NOX flows | `buyEscrowed` holds the price; `confirm` by the buyer, or `collect` by anyone after `DELIVERY_WINDOW`, pays it less the fee. `contest` pulls the jury fee from the buyer: if the delivery holds, the seller is paid; if not, the buyer is refunded and the bond of the seller is slashed, half to the buyer; if the jury fails, the buyer is refunded and the fee returned. A score challenge pulls the jury fee and a deposit equal to the stake of the listing: if the score holds, the deposit goes to the payout address of the listing; if not, it returns to the challenger and the seller is slashed for the challenger. A bounty poster pays the reward and the jury fee; the owner of the earliest passing claim is paid the reward less the fee; an unmet bounty returns the reward. The jury fee is shared by the majority jurors; the remainder is sent to the unspendable 0x...dEaD address (the supply is not reduced, unlike the T1 burns). An appeal pulls `APPEAL_SEATS` seat locks. |
| Trust | The majority of the drawn jurors re-runs the evidence honestly; seats follow warmed bond. |

## 5. Release attestation

| | |
|---|---|
| Purpose | A release digest counts once bonded machines that rebuilt it have attested it and no challenge stands. After `GENESIS_PERIOD` the bond accepts registrations only on such releases. |
| Called by | Kind 30, encoded by `userland/nonos_nox_work/src/v12_calls.rs`; the wallet names the contract (`capsule_wallet_nonos/src/wallet/intent/text.rs`). The market reads `reproduced`, view 90, and `claimOf`, view 91, for each proof anchor word of a release and its package hash: the Marketplace card says whether the release was rebuilt elsewhere, and a release whose claim a jury refuted is withdrawn and not installed (`capsule_market/src/work/rebuilt.rs`, `install_ready/withdrawn.rs`, `capsule_app_store/src/store/rebuilt.rs`). No OS updater reads it. |
| Contract | `NoxReleaseRegistry.vy`. |
| NOX flows | An attester locks one seat lock behind the digest for `WINDOW`. A challenger pays the jury fee and a stake. If the release reproduces, the stake goes to the attesters' owners; if not, the stake returns and each attester is slashed, half to the challenger. The jury fee goes to the majority jurors; a failed jury refunds both. |
| Trust | Attesters rebuilt the release; a challenge reaches a jury within `WINDOW`. |

Fixed at deployment: bond, jury, jury fee, challenge stake.

## 6. Encrypted package escrow, chunk disputes and refunds

| | |
|---|---|
| Purpose | A package sold encrypted under a fresh key per buyer: the payee is paid only after revealing the key and a dispute window in which any chunk that does not decrypt to its listed hash refunds the buyer whole. |
| Called by | Kinds 9 to 12 and 18 and views 20 to 27 through the order flow of the wallet (`capsule_wallet_nonos/src/wallet/order/`) and the ORDER_STATUS and ORDER_DELIVERED of the meter (`userland/nonos_nox_meter`); terms, ids, chunk trees, ciphers, disputes and deposit addresses from `userland/nonos_nox_chunks`; the `Delivered` log read by the DELIVERED of settle_proto (`delivered_log.rs`); the domain "NONOS Escrow" checked at the start of settle with `MAX_DELIVERY` and `DISPUTE_WINDOW` (`capsule_nox_settle/src/chain/check.rs`, `times.rs`). The `deliver(terms, key)` of the payee is not in the OS tables: it is the step of the seller (`nonos-mk escrow-serve` keeps the key for it). |
| Contract | `NoxChunkEscrow.vy` with `escrow_chunk.vy`, `settle_ledger.vy`, `settle_pools.vy`, `fee_split.vy`, `nox_flow.vy`; each deposit address an EIP-1167 clone of `NoxDepositForwarder.vy`. |
| NOX flows | `fund` pulls the terms' amount from the caller, `fundFrom` from the CREATE2 deposit address of the order, exactly the amount; the ledger holds it under a cap. `release`, after the `deliver` of the payee and a 3-day window, credits the payee the amount less the 10% fee, split as on the settlement into the credit of the team and the pools of the escrow itself, both weighted to the payee. A proven bad chunk (`dispute`) or no delivery by the terms' deadline lets `refund` credit the whole amount, with no fee, to the address the terms commit to; `refund` also sweeps NOX left at the deposit address to that address. Every payout is a credit withdrawn by `withdrawCredit`. |
| Trust | The buyer checked the offer before funding (the chunk hashes make `chunkRoot`, the ciphertext makes `cipherRoot`). The key of the payee is fresh per order. The escrow neither locks nor slashes the bond of the payee, and checks `bondId` against nothing. |

Fixed at deployment: token, forwarder, team address, held-funds cap start
and ceiling. The money is `formal/Formal/Nox/Escrow*.lean` and
`Forwarder.lean`; where the contract goes beyond the model (the terms'
own deadline within `MAX_DELIVERY`, a disputed state before the refund,
the sweep, the pools' claims) is stated in
`nox/vyper/docs/specification-escrow.md`. The hash the OS pins for deposit
addresses (`forwarder_initcode_hash` in `nonos_nox_config/src/escrow.rs`)
must be the `FORWARDER_INITCODE_HASH()` of the escrow: the Vyper clone initcode
has a 9-byte loader, where `nonos_nox_chunks::clone_initcode_hash`
assumes the 10-byte one. The hash is generated, never typed in:
`nox/vyper/tools/escrow_pins.py` deploys the set with `deploy_plan` in a
local EVM from the devnet inputs of [`nox/vyper/tools/devnet.py`](../../nox/vyper/tools/devnet.py), reads
`FORWARDER_INITCODE_HASH()` and writes `nonos_nox_config/src/escrow_pins.rs`;
`--check` fails on any difference, in `nox-vyper.yml` and in
`tests/test_escrow_pins.py`. Only the devnet (31337, a `devnet` build) has a
pinned hash. Mainnet and Sepolia have none until the set is deployed there,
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
| Called by | Kinds 6 and 7 (`capsule_wallet_nonos/src/wallet/intent/entry_publish.rs`, `entry_release.rs`), read back by view 40 (`landed_read.rs`, `landed.rs`); settle LISTING, op 11, which scans the `Published` and `Withdrawn` logs (`capsule_nox_settle/src/handlers/listing.rs`, `settle_proto/src/registry_log.rs`, `registry_current.rs`); the domain "NONOS Listing", view 41, checked at the start of settle (`capsule_nox_settle/src/chain/check.rs`). |
| Contract | `NoxListingRegistry.vy`: `publish(bytes32,bytes32,bytes32,bytes32,bytes32,string)` 0x8a6b25dd, `withdraw(bytes32,bytes32)` 0x63615149, `releaseOf(bytes32,bytes32)` 0xfb9006bf, `eip712Domain()`, `listingIdOf`; events `Published(bytes32,bytes32,bytes32,bytes32,string)` with listing id, release id and bond id indexed, and `Withdrawn(bytes32,bytes32)`. The listing id is recomputed as `keccak256(abi.encode(LISTING_TAG, publisherKey, appIdHash))`. |
| NOX flows | None. No approve names this contract as spender. |
| Trust | The contract cannot check the Ed25519 or ML-DSA-65 signature of the publisher. `bondId` is a `NoxMachineBond` machine id: `publish` requires the caller to be its operator and the machine active, and the first publish of a `(listingId, releaseId)` row binds the row to it. Only the operator of that machine, while it is active, publishes the row again (updating its hash and URI) or withdraws it; a withdrawal is final. Readers accept a row only when its `releaseHash` matches a document that publisher signed and its `bondId` is the machine that `NoxWorkSettlement.listingOf` records for the work listing the publisher-signed commerce block names. A commerce block in another settle mode names no machine, so no reader can tell such a row from one published first by another machine. |

No admin, no upgrade. Fixed at deployment: the machine bond. Constant:
`MAX_URI`, the `MAX_URL` of the OS. The registry is deployed after the chunk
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

## 8. Proof anchors

| | |
|---|---|
| Purpose | Record that a 32-byte hash existed by a given block, under a kind and a scope: a release proof anchors. |
| Called by | Kind 8, one kind-1 anchor per `proof_anchors` word of a schema 3 release, scoped to the listing id (`capsule_wallet_nonos/src/wallet/intent/entry_release.rs`); view 50 `anchoredAt(bytes32,uint8,bytes32)` read back by `landed.rs`. |
| Contract | `NoxProofAnchor.vy`: `anchor(bytes32,uint8,bytes32)` 0x5c4993f7, `anchoredAt(bytes32,uint8,bytes32)` 0xc4aea52d returning the block number as `uint64`; event `Anchored(bytes32,uint8,bytes32,address)` with the anchor, kind and scope indexed and the sender as data. |
| NOX flows | None. |
| Trust | Anyone may anchor. The first anchoring of a triple is kept; a later one is not refused and changes nothing, so a wallet that sends a repeated `proof_anchors` word or resends an anchor still lands. An anchor proves the hash existed by that block, not who made it. |

No admin, no upgrade. Fixed at deployment: nothing. Constant:
`RELEASE_PROOF`, kind 1, the only kind; any other kind and a zero anchor
are refused, and a further kind is a new deployment. Deployed last by
`nox/vyper/tools/deploy_plan.py`.

## 9. Proof bounties

| | |
|---|---|
| Purpose | A reward for a proof of a sealed Lean statement, or for passing tests sealed to the drawn jurors, paid only to work a jury of bonded machines finds passes. |
| Called by | Kind 31 (`nonos_nox_work/src/v12_calls.rs`, `sealed.rs`); the `Posted` of the feed, `Won` and `Unmet` (`settle_proto/src/market/proof.rs`). |
| Contract | `NoxProofBounty.vy`: `proof_state.vy`, `proof_claims.vy`, `proof_judging.vy`, `proof_seal.vy`, with `nox_flow.vy`. A client of `NoxMachineBond` and `NoxJury`, named by both at their construction. |
| NOX flows | `post` and `postSealed` pull the reward and the jury fee whole. Each claim locks one seat lock of the bond of the claiming machine until the bounty closes. With nothing revealed, `judge` credits the poster both. Otherwise the verdict of the jury credits the jury fee to the owners of the majority jurors, remainder burned, and the reward to the owner of the earliest passing revealed claim, or back to the poster when none passes; a failed jury returns both. A sealed-tests bounty whose first panel the poster never sealed, or whose verdict says the seal did not open, shares the reward among the owners of the revealed claimants. No fee is taken and a failed proof is not slashed. Every payout is a credit withdrawn by `withdrawCredit`. |
| Trust | The majority of the drawn jurors runs the check honestly; a juror that leaks sealed tests is not caught on chain. |

Fixed at deployment: bond, jury, jury fee. The Vyper port has no
timelock, guardian, pause or `setJuryFee` of the Solidity reference
(`nox/package/contracts/src/NoxProofBounty.sol`, a test reference for the
differential fuzz that is never deployed); its money is
`formal/Formal/Nox/Bounty*.lean` (P8, P14 and P15 of `PROOF-BOUNTY.md`,
every closing paying exactly reward and fee, a default paying only
claimants and jurors, the rest burned), and
`nox/vyper/tests/test_differential_bounty.py` compares it with the
reference on fuzzed bounties.

## 10. Private payments and meter funding

| | |
|---|---|
| Purpose | Private NOX transfers with one proof and one transaction, and the source the meter is funded from. |
| Called by | `userland/capsule_shield` and `userland/shield_core`; the CLAIM of the meter, op 16, against the ABI of the Sepolia pool (kind 20, views 60, 61 and 70 to 75). |
| Contract | `NoxShieldPool.vy` (`settle`, `claim`, `owed`, `spent`, `root`). Its transfer proof and verifier are not built (`docs/security/private-transfers.md`). |
| NOX flows | The deposit of the sender enters the pool on `settle`; the amount is paid to the counterparty, or credited when the payment fails and claimed later; the fee and tip are paid in ETH to the payee the submitter names. No NOX fee split. Amounts are multiples of `UNIT`. |
| Trust | The verifier pinned by code hash is sound; no contract moves funds on a verifier below `FUNDS_THRESHOLD_BITS`. |

## OS features with no on-chain piece

- City visits and naming: `userland/city_agora` exchanges `Hello` frames
  over Nym, and a peer is known by the SHA-256 of its Nym address.
- Capsule signing roots and publisher key revocation: the trust anchor
  policy is built into the kernel image
  (`docs/security/boot-chain-and-signatures.md`).
- NOX staking: the wallet reads a staking contract behind a proxy
  (`capsule_wallet_nonos/src/wallet/nox/staking.rs`), outside this set.
