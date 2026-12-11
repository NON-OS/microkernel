# What the OS needs on chain

This page lists each on-chain record or payment the operating system
expects, the contract in `nox/vyper/src` that serves it, and what that
contract does with NOX. None of the contracts is deployed. The contracts are
specified in `nox/vyper/docs/specification.md`, their trust in
`nox/vyper/docs/threat-model.md`, their money in `nox/vyper/docs/economics.md`,
and their interface to the OS in `abi/NOX_WORK_V1.md` and
`abi/NOX_WORK_V1_CALLS.md`.

## The token

$NOX is the ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`. Its
proxy runs the final implementation, with no upgrade path, blacklist, pause
or mint; its Safe can only lower the tax on the listed pair. Transfers
between a wallet and a contract are untaxed, so every payment below arrives
whole, and `nox_flow.vy` refuses one that does not.

| Fact | Value | Command |
|---|---|---|
| Implementation | `0x961df76e76c4455fb7580A5E0330F03e4C07d409` | `cast storage 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc --rpc-url "$ETH_RPC_URL"` |
| Upgrade block | 26,574,147 | `jq .deployed.upgrade_block nox/vyper/tools/final_token_pin.json` |
| Version string | `NONOS_NOX_FINAL` | `cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "noxVersion()(string)" --rpc-url "$ETH_RPC_URL"` |
| Buy and sell tax | 0 and 300 basis points (first two words) | `cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "fees()(uint256,uint256,uint256,uint256,uint256,uint256,uint256)" --rpc-url "$ETH_RPC_URL"` |

## How the OS reaches the chain

Every OS call to a contract goes through two tables in
`userland/settle_proto/src`: `kinds.rs` (the calls the wallet and meter may
sign, by selector) and `views.rs` (the reads, by number). Addresses, EIP-712
domains, tags and price units are in `userland/nonos_nox_config`.
`capsule_nox_settle` reads and broadcasts over Nym or Tor and holds no key;
the wallet (`capsule_wallet_nonos`) and the meter (`capsule_payment`) sign
through the keyring. The wallet has two market modes
(`capsule_wallet_nonos/src/wallet/publisher/market.rs`): Work, served by the
work contracts, and Listing, which calls an Escrow, served by
`NoxChunkEscrow`, a ListingRegistry, served by `NoxListingRegistry`, a
ProofAnchor, served by `NoxProofAnchor`, and a ListingBond that exists in
no source tree here.

## Token reads after the final upgrade

The final implementation removed the blacklist and swap settings and their
getters. Against it, `isBlacklisted(address)`, `blacklisted(address)`,
`autoSwapEnabled()` and `v2Initialized()` revert; `feeExempt(address)`,
`paused()` (false), `fees()`, `autoSwapThreshold()` and `maxAutoSwapChunk()`
answer. Each is reproduced by

    cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "<signature>" [address] --rpc-url "$ETH_RPC_URL"

Two OS paths read removed getters:

- `userland/capsule_nox_settle/src/chain/flags.rs` (D11) clears an address
  only when `feeExempt` is true and `isBlacklisted` is false, and treats a
  revert as false. Against the final token every address fails the check.
- `userland/shield_core/src/evm/swap/reads.rs` reads `blacklisted`,
  `autoSwapEnabled` and `v2Initialized`, which revert.

`userland/nonos_nox_config/README.md` describes the token as it was before
the final implementation.

## OS and Vyper ABI differences

The Vyper set is the source of truth, and the OS tables follow it.
`nox/vyper/tests/test_os_abi.py`, part of `tools/run_tests.sh`, compiles
the set with the pinned vyper and fails when an entry of `kinds.rs`,
`views.rs` or `market/topics.rs` has no function or event of the same
signature, selector, argument forms and indexed parameters in the contract
its slot names. Each config slot is served by a contract of the set
(`Settlement`, `PublisherBond`, `Jury`, `ReleaseRegistry`, `Escrow` by
`NoxChunkEscrow`, `ProofBounty` by `NoxProofBounty`, `ListingRegistry` by
`NoxListingRegistry`, `ProofAnchor` by `NoxProofAnchor`), has none
(`NoxToken`, `AmountPolicy`), or is
exempt (`ShieldPool`: the deployed Sepolia pool, Solidity; the Vyper
NoxShieldPool ABI differs and is aligned separately); entries on a slot
with none or exempt are not compared. The test also holds
`settle_proto/src/delivered_log.rs` `Delivered(bytes32,bytes32)`, its
order id indexed, to `NoxChunkEscrow`; `settle_proto/src/registry_log.rs`
`Published` and `Withdrawn` (topic0 as pinned in `registry_topics.rs`, the
indexed parameters as the reader takes them) to `NoxListingRegistry`; and
the answers the landed check of the wallet reads
(`capsule_wallet_nonos/src/wallet/intent/landed.rs`), `releaseOf` four
words and `anchoredAt` one `uint64`, to the two contracts. The
differences that remain:

| OS expects | Vyper set has | Where the OS uses it |
|---|---|---|
| `bond`, `setDeliveryAgent`, `requestUnbond`, `withdraw` (kinds 2 to 5); `bondOf`, `deliveryAgentOf`, `MIN_BOND` (views 30, 32, 33), all on the `PublisherBond` slot | absent from `NoxMachineBond` | the publisher bond of the Listing market (`capsule_wallet_nonos/src/wallet/publisher/market.rs`), offered only where the slot holds a Listing bond; the test lists these seven entries and requires them absent from `NoxMachineBond` |
| `seal(bytes32,bytes32,bytes[5])` 0x58df6d38 (kind 31) | `NoxProofBounty.seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))`, the same calldata under another selector, and a fallback that serves 0x58df6d38: Vyper has no static array of `bytes` | `nonos_nox_work/src/sealed.rs`; the test requires the twin and the fallback |
| `claim(uint64,address)` 0x881a1ce0 (kind 20), `claimable(uint64,address)` and `amountPolicy()` (views 60, 61) on the Shield pool | `NoxShieldPool.claim(address,address)` 0x21c0b342 and `owed(address,address)` 0x28079e4a; no `amountPolicy` | the meter CLAIM and ORDER_STATUS, settle start-up check of the pool, `shield_core` claim and recoverable read; these follow the deployed Sepolia pool (Solidity) and are aligned separately |
| `shield_core` other pool calls (`betaRefund`, `betaRefundable`, `commitRoot`, deposits and settlement) and the pool `AmountPolicy` (views 70 to 75); `nonos_nox_config` `SHIELD_EVENTS` | `NoxShieldPool` has `settle(bytes,bytes,address)`, `spent`, `root`, `count`, one event `Transfer(uint256,bytes32)` and no policy | `shield_core`, `capsule_shield`, the ORDER_NEW of the meter; those of the Sepolia pool, as above |

Selectors are reproduced by `vyper -f method_identifiers
nox/vyper/src/<Contract>.vy` and `cast sig "<signature>"`; events by
`vyper -f abi nox/vyper/src/<Contract>.vy`.

The settlement `GRACE()` and the settlement and bond
`eip712Domain()` are getters of the Vyper set: `GRACE` mirrors
`settle_channels.vy`, and each domain is the one `eip712_sig.vy` and
`bond_slash.vy` sign under (`nox/vyper/tests/test_domain_views.py`). The OS
reads no fee from the settlement: the fee is `FEE_DIVISOR` in
`fee_split.vy`, a tenth, and no OS code needs it. The bond has no
`UNBOND_DELAY()` or `escrow()`, so `capsule_nox_settle/src/chain/check.rs`
reads neither; it checks the settlement and the bond by their domains.
Against the Vyper set every work contract still fails the token flags
above.

## Constants

Each figure in the sections below is a constant of the Vyper set.

| Constant | Value | Command |
|---|---|---|
| `EXIT_DELAY`, `WARMUP`, `GENESIS_PERIOD` | 21, 7 and 180 days | `grep -n "^EXIT_DELAY\|^WARMUP\|^GENESIS_PERIOD" nox/vyper/src/bond_state.vy` |
| bond clients, enrolment roots, genesis releases | at most 4 each, the registry being the first client | `grep -n "^MAX_" nox/vyper/src/bond_state.vy` |
| `seatLock()` | minimum bond / 10 | `grep -n -A5 "def seatLock" nox/vyper/src/NoxMachineBond.vy` |
| fee and split | amount / 10; team 3/10, creators 1/5, work the rest | `sed -n "/^FEE_DIVISOR/p;/^def parts/,/^$/p" nox/vyper/src/fee_split.vy` |
| `EPOCH` | 604,800 s | `grep -n "^EPOCH" nox/vyper/src/settle_ledger.vy` |
| `GRACE`, `MAX_BATCH` | 86,400 s, 64 vouchers | `grep -n "^GRACE\|^MAX_BATCH" nox/vyper/src/settle_channels.vy` |
| `DELIVERY_WINDOW` | 259,200 s | `grep -n "^DELIVERY_WINDOW" nox/vyper/src/settle_orders.vy` |
| `MAX_CLAIMS`, `REVEAL_MIN` | 8, 86,400 s | `grep -n "^MAX_CLAIMS\|^REVEAL_MIN" nox/vyper/src/settle_bounties.vy` |
| `SIZE`, `MAJORITY`, `APPEAL_WINDOW`, `APPEAL_SEATS`, `MAX_CLIENTS` | 5, 3, 172,800 s, 5, 4 | `grep -n "^SIZE\|^MAJORITY\|^APPEAL\|^MAX_CLIENTS" nox/vyper/src/jury_state.vy` |
| `WINDOW`, `QUORUM`, `MAX_ATTESTERS` | 7 days, 3, 9 | `grep -n "^WINDOW\|^QUORUM\|^MAX_ATTESTERS" nox/vyper/src/registry_state.vy` |
| `PROOF_MAX`, `UNIT` | 16,384 bytes, 10**9 base units | `grep -n "^PROOF_MAX" nox/vyper/src/NoxShieldPool.vy; grep -n "^UNIT" nox/vyper/src/shield_record.vy` |
| escrow `MAX_DELIVERY`, `DISPUTE_WINDOW` | 604,800 s, 259,200 s, as `nonos_nox_config/src/escrow.rs` | `grep -n "^MAX_DELIVERY_S\|^DISPUTE_WINDOW_S" nox/vyper/src/NoxChunkEscrow.vy` |
| escrow chunk, Merkle path | 1024 bytes, at most 40 nodes | `grep -n "^CHUNK\|^MAX_DEPTH" nox/vyper/src/escrow_chunk.vy` |
| proof bounty `SUBJECT_PROOF`, `MAX_CLAIMS`, `MIN_REVEAL`, `SEAL_FAILED_BIT`, `WRAP_LEN` | 5, 8, 86,400 s, 7, 80 bytes | `grep -n "^SUBJECT_PROOF\|^MAX_CLAIMS\|^MIN_REVEAL\|^SEAL_FAILED_BIT\|^WRAP_LEN" nox/vyper/src/proof_state.vy` |
| `PROVABLE_BITS`, `FUNDS_THRESHOLD_BITS` | 78, 100 | `grep -n "BITS: public" nox/vyper/src/NoxV4Verifier.vy` |
| listing registry `MAX_URI` | 256 bytes, settle_proto `MAX_URL` | `grep -n "^MAX_URI" nox/vyper/src/NoxListingRegistry.vy; grep -n "MAX_URL" userland/settle_proto/src/fetch/form.rs` |
| proof anchor `RELEASE_PROOF` | 1 | `grep -n "^RELEASE_PROOF" nox/vyper/src/NoxProofAnchor.vy` |

## 1. Machine bond and publisher admission

| | |
|---|---|
| Purpose | One TPM, one machine, with NOX locked behind everything it signs. A machine must be bonded to sell, attest, claim bounties or sit on a jury, and the listings of a publisher are admitted to other machines' maps only while its bond is active. |
| Called by | Kinds 27 and 28 (`capsule_wallet_nonos/src/wallet/publish/work_flow.rs`, `src/wallet/intent/`), encoded in `userland/nonos_nox_work`; `machineOf`, view 81, read back before listing; map admission by `isActive`, view 31; the bond records of the market feed (`settle_proto/src/market/bond.rs`). |
| Contract | `NoxMachineBond.vy` with `NoxQuoteCheck.vy`. |
| NOX flows | The caller of `register` pays at least the minimum bond into the bond contract. No fee is taken. A proven equivocation or contradiction, or the slash of a client, takes the whole bond: half is credited to the prover, half is shared over active bond, or credited to the treasury when none is active. A juror that does not keep its seat forfeits up to one seat lock to those that did. `withdrawBond` credits the bond `EXIT_DELAY` after `requestExit`. Every payout is a credit its holder withdraws. |
| Trust | The enrolment roots name genuine TPMs; a TPM signs only what the kernel measured; the genesis releases count for `GENESIS_PERIOD`; jury seats follow warmed bond, bounded by the cap and the enrolled TPMs. |

Fixed at deployment: token, treasury, settlement, jury, registry and quote
check addresses, the further clients, the enrolment roots, the genesis
releases, the minimum bond, the cap start and ceiling.

## 2. Paid installs and work listings

| | |
|---|---|
| Purpose | A bonded machine lists an application, skill pack or model pack; a buyer pays once and the OS installs it while the chain shows a paid order. |
| Called by | Kind 21 (`work_flow.rs`); the meter BUY and OWNED, kind 22 (`userland/capsule_payment`, `userland/nonos_nox_meter`); settle PURCHASED, op 13; the work gate of the market, views 80 and 82 (`capsule_market/src/work`); `verify_purchase` (`userland/nonos_nox_receipt`). The flow is `nox/package/contracts/spec/INSTALL-GATE.md`. |
| Contract | `NoxWorkSettlement.vy`: `settle_listings.vy`, `settle_orders.vy`, `settle_pools.vy`. |
| NOX flows | On `list`, a stake of at least one seat lock is locked in the bond of the machine until delisting and every open order closes. On `buy`, the price moves from the buyer to the settlement and settles at once: the payout address is credited the price less the fee, and the fee is split into the team credit, the creator pool (weighted to the payout address) and the work pool. Pools are claimed per epoch. A free listing moves nothing. |
| Trust | the machine of the seller was active at listing and at purchase. The package is the same bytes for every buyer, so payment is the install gate, not encryption. A paid order has no refund call. |

Fixed at deployment: token, bond, jury, team address, held-funds cap start
and ceiling, jury fee. One purchase covers every release of a catalogue
entry, since the listing `contentHash` is the entry id. `delist` stops
new purchases; existing orders stand.

## 3. Pay-per-use channels

| | |
|---|---|
| Purpose | A prefunded channel from the meter to a payee, settled with signed cumulative vouchers: per call, per second, per byte. |
| Called by | The meter OPEN, TOPUP and DRAIN; settle SETTLE, op 10, and CHANNEL_STATE; the drain of the installer before a paid install (`userland/capsule_installer/README.md`); kinds 13 to 16, views 10 to 14. |
| Contract | `NoxWorkSettlement.vy`: `settle_channels.vy`, `settle_channel_views.vy`, `channel_vouchers.vy` (domain "NONOS Settlement", version 1). |
| NOX flows | The payer deposits on `open` and `topUp`. Each `settle` pays the excess of the cumulative total of a voucher over what is already settled, never above the deposit, less the fee, the payee weighted in the creator pool. After expiry plus `GRACE`, `close` credits the rest to the reclaim address. |
| Trust | The payer trusts the payee to serve while vouchers arrive; the payee trusts the deposit. A replayed or reordered voucher pays nothing. The OS has no payee side for vouchers. |

## 4. Escrowed orders, contests, bounties and juries

| | |
|---|---|
| Purpose | A purchase held until the buyer confirms or the window passes, with a contest judged by a jury; bounties whose hidden tests a jury re-runs; challenges to a listing claimed score. |
| Called by | Kinds 22 to 26 and 29 through the wallet; the market feed (`settle_proto/src/market/settle.rs`, `jury.rs`; `abi/market_feed.md`); `nonos_nox_work` (`claimBounty`, `buyEscrowed`). |
| Contract | `NoxWorkSettlement.vy` (`settle_orders.vy`, `settle_disputes.vy`, `settle_bounties.vy`, `settle_bounty_close.vy`) and `NoxJury.vy`. No listing `kind` value is defined for proof work. |
| NOX flows | `buyEscrowed` holds the price; `confirm` by the buyer, or `collect` by anyone after `DELIVERY_WINDOW`, pays it less the fee. `contest` pulls the jury fee from the buyer: if the delivery holds, the seller is paid; if not, the buyer is refunded and the bond of the seller is slashed, half to the buyer; if the jury fails, the buyer is refunded and the fee returned. A score challenge pulls the jury fee and a deposit equal to the stake of the listing: if the score holds, the deposit goes to the payout address of the listing; if not, it returns to the challenger and the seller is slashed for the challenger. A bounty poster pays the reward and the jury fee; the owner of the earliest passing claim is paid the reward less the fee; an unmet bounty returns the reward. The jury fee is shared by the majority jurors, the remainder to the team address. An appeal pulls `APPEAL_SEATS` seat locks. |
| Trust | The majority of the drawn jurors re-runs the evidence honestly; seats follow warmed bond. |

## 5. Release attestation

| | |
|---|---|
| Purpose | A release digest counts once bonded machines that rebuilt it have attested it and no challenge stands. After `GENESIS_PERIOD` the bond accepts registrations only on such releases. |
| Called by | Kind 30, encoded by `userland/nonos_nox_work/src/v12_calls.rs`; the wallet names the contract (`capsule_wallet_nonos/src/wallet/intent/text.rs`). No OS updater reads `reproduced`. |
| Contract | `NoxReleaseRegistry.vy`. |
| NOX flows | An attester locks one seat lock behind the digest for `WINDOW`. A challenger pays the jury fee and a stake. If the release reproduces, the stake goes to the attesters' owners; if not, the stake returns and each attester is slashed, half to the challenger. The jury fee goes to the majority jurors; a failed jury refunds both. |
| Trust | Attesters rebuilt the release; a challenge reaches a jury within `WINDOW`. |

Fixed at deployment: bond, jury, treasury, jury fee, challenge stake.

## 6. Encrypted package escrow, chunk disputes and refunds

| | |
|---|---|
| Purpose | A package sold encrypted under a fresh key per buyer: the payee is paid only after revealing the key and a dispute window in which any chunk that does not decrypt to its listed hash refunds the buyer whole. |
| Called by | Kinds 9 to 12 and 18 and views 20 to 27 through the order flow of the wallet (`capsule_wallet_nonos/src/wallet/order/`) and the meter ORDER_STATUS and ORDER_DELIVERED (`userland/nonos_nox_meter`); terms, ids, chunk trees, ciphers, disputes and deposit addresses from `userland/nonos_nox_chunks`; the `Delivered` log read by the DELIVERED of settle_proto (`delivered_log.rs`); the domain "NONOS Escrow" checked at settle start with `MAX_DELIVERY` and `DISPUTE_WINDOW` (`capsule_nox_settle/src/chain/check.rs`, `times.rs`). The payee `deliver(terms, key)` is not in the OS tables: it is the step of the seller (`nonos-mk escrow-serve` keeps the key for it). |
| Contract | `NoxChunkEscrow.vy` with `escrow_chunk.vy`, `settle_ledger.vy`, `settle_pools.vy`, `fee_split.vy`, `nox_flow.vy`; each deposit address an EIP-1167 clone of `NoxDepositForwarder.vy`. |
| NOX flows | `fund` pulls the terms' amount from the caller, `fundFrom` from the CREATE2 deposit address of the order, exactly the amount; the ledger holds it under a cap. `release`, after the payee `deliver` and a 3-day window, credits the payee the amount less the 10% fee, split as on the settlement into the credit of the team and the pools of the escrow, both weighted to the payee. A proven bad chunk (`dispute`) or no delivery by the terms' deadline lets `refund` credit the whole amount, with no fee, to the address the terms commit to; `refund` also sweeps NOX left at the deposit address to that address. Every payout is a credit withdrawn by `withdrawCredit`. |
| Trust | The buyer checked the offer before funding (the chunk hashes make `chunkRoot`, the ciphertext makes `cipherRoot`). The key of the payee is fresh per order. The escrow neither locks nor slashes the bond of the payee, and checks `bondId` against nothing. |

Fixed at deployment: token, forwarder, team address, held-funds cap start
and ceiling. The money is `formal/Formal/Nox/Escrow*.lean` and
`Forwarder.lean`; where the contract goes beyond the model (the terms'
own deadline within `MAX_DELIVERY`, a disputed state before the refund,
the sweep, the pools' claims) is stated in
`nox/vyper/docs/specification.md`. The hash the OS pins for deposit
addresses (`forwarder_initcode_hash` in `nonos_nox_config/src/escrow.rs`)
must be the escrow `FORWARDER_INITCODE_HASH()`: Vyper clone initcode
has a 9-byte loader, where `nonos_nox_chunks::clone_initcode_hash`
assumes the 10-byte one.

## 7. Release publication and withdrawal

| | |
|---|---|
| Purpose | Each release a publisher offers, the hash of its signed release document and the URI it is fetched from, so a machine finds new and withdrawn releases from the chain. |
| Called by | Kinds 6 and 7 (`capsule_wallet_nonos/src/wallet/intent/entry_publish.rs`, `entry_release.rs`), read back by view 40 (`landed_read.rs`, `landed.rs`); settle LISTING, op 11, which scans the `Published` and `Withdrawn` logs (`capsule_nox_settle/src/handlers/listing.rs`, `settle_proto/src/registry_log.rs`, `registry_current.rs`); the domain "NONOS Listing", view 41, checked at the start of the settle (`capsule_nox_settle/src/chain/check.rs`). |
| Contract | `NoxListingRegistry.vy`: `publish(bytes32,bytes32,bytes32,bytes32,bytes32,string)` 0x8a6b25dd, `withdraw(bytes32,bytes32)` 0x63615149, `releaseOf(bytes32,bytes32)` 0xfb9006bf, `eip712Domain()`, `listingIdOf`; events `Published(bytes32,bytes32,bytes32,bytes32,string)` with listing id, release id and bond id indexed, and `Withdrawn(bytes32,bytes32)`. The listing id is recomputed as `keccak256(abi.encode(LISTING_TAG, publisherKey, appIdHash))`. |
| NOX flows | None. No approve names this contract as spender. |
| Trust | The contract cannot check the publisher Ed25519 or ML-DSA-65 signature. `bondId` is a `NoxMachineBond` machine id: `publish` requires the caller to be its operator and the machine active, and the first publish of a `(listingId, releaseId)` row binds the row to it. The operator of Only that machine, while it is active, publishes the row again (updating its hash and URI) or withdraws it; a withdrawal is final. Readers accept a row only when its `bondId` is the bond the publisher-signed commerce block names and its `releaseHash` matches a document that publisher signed. |

No admin, no upgrade. Fixed at deployment: the machine bond. Constant:
`MAX_URI`, the OS `MAX_URL`. The registry is deployed after the chunk
escrow by `nox/vyper/tools/deploy_plan.py` and is no client of the bond.
The wallet `bond_id` is the Listing market
`keccak256(abi.encode(BOND_TAG, payee, publisherKey))`
(`marketplace_abi/src/ids/derive.rs`), not a machine id, and the wallet
offers release rows only in the Listing market (`publisher/market.rs`);
a publish naming that id is refused unless it is a machine id whose
operator sends it. A machine that is no longer active can neither update
nor withdraw its rows; readers drop rows of an inactive bond with
`NoxMachineBond.isActive`. Specification and limits:
`nox/vyper/docs/specification.md`, `nox/vyper/docs/threat-model.md`.

## 8. Proof anchors

| | |
|---|---|
| Purpose | Record that a 32-byte hash existed by a given block, under a kind and a scope: the proof anchors of a release. |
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
| Called by | Kind 31 (`nonos_nox_work/src/v12_calls.rs`, `sealed.rs`); the feed `Posted`, `Won` and `Unmet` (`settle_proto/src/market/proof.rs`). |
| Contract | `NoxProofBounty.vy`: `proof_state.vy`, `proof_claims.vy`, `proof_judging.vy`, `proof_seal.vy`, with `nox_flow.vy`. A client of `NoxMachineBond` and `NoxJury`, named by both at their construction. |
| NOX flows | `post` and `postSealed` pull the reward and the jury fee whole. Each claim locks one seat lock of the bond of the claiming machine until the bounty closes. With nothing revealed, `judge` credits the poster both. Otherwise the jury verdict credits the jury fee to the majority jurors' owners, remainder to the treasury, and the reward to the owner of the earliest passing revealed claim, or back to the poster when none passes; a failed jury returns both. A sealed-tests bounty whose first panel the poster never sealed, or whose verdict says the seal did not open, shares the reward among the revealed claimants' owners. No fee is taken and a failed proof is not slashed. Every payout is a credit withdrawn by `withdrawCredit`. |
| Trust | The majority of the drawn jurors runs the check honestly; a juror that leaks sealed tests is not caught on chain. |

Fixed at deployment: bond, jury, treasury, jury fee. The Vyper port has no
timelock, guardian, pause or `setJuryFee` of the Solidity reference
(`nox/package/contracts/src/NoxProofBounty.sol`); its money is
`formal/Formal/Nox/Bounty*.lean` (P8, P14 and P15 of `PROOF-BOUNTY.md`,
every closing paying exactly reward and fee, a default paying only
claimants, jurors and the treasury), and
`nox/vyper/tests/test_differential_bounty.py` compares it with the
reference on fuzzed bounties.

## 10. Private payments and meter funding

| | |
|---|---|
| Purpose | Private NOX transfers with one proof and one transaction, and the source the meter is funded from. |
| Called by | `userland/capsule_shield` and `userland/shield_core`; the CLAIM of the meter, op 16, against the ABI of the Sepolia pool (kind 20, views 60, 61 and 70 to 75). |
| Contract | `NoxShieldPool.vy` (`settle`, `claim`, `owed`, `spent`, `root`). Its transfer proof and verifier are not built (`docs/security/private-transfers.md`). |
| NOX flows | the deposit of the sender enters the pool on `settle`; the amount is paid to the counterparty, or credited when the payment fails and claimed later; the fee and tip are paid in ETH to the payee the submitter names. No NOX fee split. Amounts are multiples of `UNIT`. |
| Trust | The verifier pinned by code hash is sound; no contract moves funds on a verifier below `FUNDS_THRESHOLD_BITS`. |

## OS features with no on-chain piece

- City visits and naming: `userland/city_agora` exchanges `Hello` frames
  over Nym, and a peer is known by the SHA-256 of its Nym address.
- Capsule signing roots and publisher key revocation: the trust anchor
  policy is built into the kernel image
  (`docs/security/boot-chain-and-signatures.md`).
- NOX staking: the wallet reads a staking contract behind a proxy
  (`capsule_wallet_nonos/src/wallet/nox/staking.rs`), outside this set.
