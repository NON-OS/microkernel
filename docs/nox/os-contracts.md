# What the OS needs on chain

Status: draft. Nothing here is deployed. Where this page names a contract
that does not exist in `nox/vyper/src`, it is proposed, and its name,
calls and constants are proposals.

This page lists each on-chain record or payment the NØNOS operating system
expects, in the order the OS needs them, and says for each whether a
contract in `nox/vyper/src` already serves it or a new one is needed. It
is for whoever builds the next contracts and whoever wires the OS to them.

The token is $NOX at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`, in its
final implementation since block 26,574,147: no upgrade path, and a Safe
whose only power is lowering the 0% buy and 3% sell tax on the listed pair.
Transfers between a wallet and a contract are untaxed, so every payment
below arrives whole, and `nox_flow.vy` refuses one that does not. The
existing contracts are specified in `nox/vyper/docs/specification.md`,
their trust in `nox/vyper/docs/threat-model.md`, their money in
`nox/vyper/docs/economics.md`, and their map in `abi/NOX_CONTRACTS.md`.

## How the OS reaches the chain

Every OS call to a contract goes through two tables in
`userland/settle_proto/src`: `kinds.rs` (the calls the wallet and meter may
sign, by selector) and `views.rs` (the reads, by number). Addresses,
EIP-712 domains, tags and price units are in `userland/nonos_nox_config`.
`capsule_nox_settle` reads and broadcasts over Nym or Tor and holds no key;
the wallet (`capsule_wallet_nonos`) and the meter (`capsule_payment`) sign
through the keyring. The OS has two market modes
(`capsule_wallet_nonos/src/wallet/publisher/market.rs`): Work, served by
the existing work contracts, and Listing, which calls an Escrow, a
ListingBond, a ListingRegistry and a ProofAnchor that exist in no source
tree here.

## Token reads after the final upgrade

The final $NOX implementation removed the blacklist, pause and swap
settings, and their getters with them. Read on mainnet at block 26574794,
`isBlacklisted(address)` and `blacklisted(address)` revert, while
`feeExempt(address)` still answers. Two OS paths read the removed getters:

- `userland/capsule_nox_settle/src/chain/flags.rs` (D11) treats an address
  as cleared only when `feeExempt` is true and `isBlacklisted` is false, and
  treats a revert as "no". Against the final token every address fails the
  check. Since transfers between wallets and contracts are untaxed and no
  address can be blacklisted, the check no longer guards anything; it should
  be replaced by a check that the token reports `noxVersion()` equal to
  `NONOS_NOX_FINAL`.
- `userland/shield_core/src/evm/swap/reads.rs` reads `paused`,
  `blacklisted`, `autoSwapEnabled` and `v2Initialized`, which also revert
  now. Its swap estimate should read only what the final implementation
  keeps: `fees`, `feeExempt`, `autoSwapThreshold` and `maxAutoSwapChunk`.

## OS and Vyper ABI differences

The OS tables were written against the Solidity reference in
`nox/package/contracts`. Compiling `nox/vyper/src` with the pinned vyper
0.4.3 and comparing selectors and event signatures gives these
differences. Each makes the OS refuse or misread the Vyper set, so they
come before any new contract.

| OS expects | Vyper set has | Where the OS uses it |
|---|---|---|
| `withdrawCredit(address)` 0x6c8cc9d9 on the settlement (kind 17) | `withdraw_credit(address)` 0x1233f45e | wallet and meter withdrawals |
| `claimPool(uint8,uint64,address)` 0xd8c04440 (kind 26) | `claim_pool(uint8,uint256,address)` 0x5ffbb9ba | creator and work pool claims |
| `FeeTaken(bytes32,uint256,uint64)` | `FeeTaken(bytes32,uint256,uint256)` | `settle_proto/src/market/topics.rs`, the sales feed of the City |
| `eip712Domain()` (ERC-5267) on settlement and bond (views 18, 37) | absent | `capsule_nox_settle` start-up check: a contract whose domain it cannot read is treated as not deployed |
| `GRACE()`, `feeBps()` on the settlement (views 16, 17) | `GRACE` and the fee are constants with no getter | meter and wallet |
| `bond`, `setDeliveryAgent`, `requestUnbond`, `withdraw` (kinds 2 to 5); `bondOf`, `deliveryAgentOf`, `MIN_BOND`, `UNBOND_DELAY`, `escrow()` (views 30, 32 to 34, 36) | absent | the publisher bond of the Listing market; `abi/NOX_WORK_V1.md` already records that these revert on the work set |

The other settlement, bond, jury and registry selectors in kinds 13 to 30 and views 10 to 15, 31, 35 and 80 to 82 match.
Settle start-up check also reads `feeExempt` and `isBlacklisted` on
$NOX; `userland/nonos_nox_config/README.md` still describes the V3_1
token, and whether the final implementation answers both reads was not
checked for this page.

Proposed fix: rename the two settlement functions and widen the OS epoch
to `uint256` (or narrow those of the contract), add the three views, and add a
parity test to `nox/vyper/tests` that holds `kinds.rs`, `views.rs` and
`market/topics.rs` to the compiled ABI, as
`nox/package/contracts/tools/kinds_parity.py` does for the reference. The
settlement has 1,101 bytes left under EIP-170 (`nox/vyper/README.md`), so
the views may need the planned move of disputes and bounties into a
contract of their own.

## 1. Machine bond and publisher admission

| | |
|---|---|
| Purpose | One TPM, one machine, with NOX locked behind everything it signs. This is the publisher stake of the Work mode: a machine must be bonded to sell, attest, claim bounties or sit on a jury, and the listings of a publisher are admitted to other machines' maps only while its bond is active. |
| Called by | Wallet registration and bond acts, kinds 27 and 28 (`capsule_wallet_nonos/src/wallet/publish/work_flow.rs`, `src/wallet/intent/`); call encoding in `userland/nonos_nox_work`; `machineOf`, view 81, read back before listing (`work_flow.rs`); world map admission by `isActive`, view 31 (`docs/roadmap/world.md`, Admission step 4); the licence records of the City (`settle_proto/src/market/bond.rs`). |
| Contract | Covered: `nox/vyper/src/NoxMachineBond.vy` (`register`, `reattest`, `topUpBond`, `warm`, `requestExit`, `withdrawBond`, `claimRewards`, `proveEquivocation`, `proveContradiction`, `isActive`, `machineOf`), with `NoxQuoteCheck.vy`. |
| NOX flows | the owner of the operator pulls at least the minimum bond into the bond contract. No fee is taken. A proven equivocation or contradiction takes the whole bond: half is credited to the prover, half is shared over active bond in proportion to bond (to the treasury when none is active). A minority juror forfeits up to its seat lock (minimum bond / 10) to the majority jurors. Exit returns the bond after 21 days. Every payout is a credit its holder withdraws. |
| Trust | The TPM enrolment roots name genuine TPMs; a TPM signs only what the kernel measured; the genesis releases are trusted for 180 days; jury seats follow warmed bond, bounded by the cap and the enrolled TPMs (`threat-model.md`). |

No admin, no upgrade. Fixed at deployment: token, treasury, settlement,
jury, registry and quote check addresses, up to three further client
contracts, up to four enrolment roots, up to four genesis releases, the
minimum bond, the cap start and ceiling. Constants: exit 21 days,
warm-up 7 days, genesis period 180 days.

## 2. Paid installs and work listings

| | |
|---|---|
| Purpose | A bonded machine lists an application, skill pack or model pack; a buyer pays once and the OS installs it while the chain shows a paid order for the meter of that machine. |
| Called by | Wallet List (kind 21, `capsule_wallet_nonos/src/wallet/publish/work_flow.rs`); meter BUY and OWNED, kind 22 (`userland/capsule_payment`, `userland/nonos_nox_meter`); settle PURCHASED, op 13 (`capsule_nox_settle`); the work gate of the market, views 80 and 82 (`capsule_market/src/work`); purchase proof `verify_purchase` (`userland/nonos_nox_receipt`). The flow is `nox/package/contracts/spec/INSTALL-GATE.md`. |
| Contract | Covered: `nox/vyper/src/NoxWorkSettlement.vy`, modules `settle_listings.vy` (`list`, `delist`, `listingOf`), `settle_orders.vy` (`buy`, `orderOf`, event `Purchased`), `settle_pools.vy` (`withdraw_credit`, `claim_pool`). Subject to the ABI differences above. |
| NOX flows | On `list`, a stake of at least the seat lock is locked in the machine bond of the seller until delisting and every open order closes. On `buy`, the price moves from the buyer to the settlement and settles at once: the payout address of the listing is credited 90%; of the 10% fee, 30% is credited to the team address, 20% to the creator pool of the epoch and 50% to its work pool, the creator pool weighted to the payout address (`settle_orders.vy` passes it as creator and no worker; the work pool is weighted to majority jurors, one unit per verdict, in `settle_disputes.vy`). Pools are claimed per weekly epoch. A free listing moves nothing. |
| Trust | the machine of the seller was active at listing and at purchase; nothing at install time judges it again. The package is the same bytes for every buyer, so payment is the install gate of the OS, not encryption. A paid order is final: there is no refund call. |

No admin, no upgrade. Fixed at deployment: token, bond, jury, team
address, held-funds cap start and ceiling, jury fee. Constants: the 10%
fee and its 30/20/50 split (`fee_split.vy`), the 7-day epoch, the cap
doubling each year.

App updates under Work need nothing more on chain: one purchase covers
every release of the catalogue entry, since the listing `contentHash` is
the entry id, and the market holds each release to its own package pin.
A listing withdrawn by `delist` stops new purchases; existing orders stand.

## 3. Pay-per-use channels

| | |
|---|---|
| Purpose | A prefunded channel from the meter to a payee, settled with signed cumulative vouchers: per call, per second, per byte. Also used for a paid install whose voucher must land before the installer goes on. |
| Called by | Meter OPEN, TOPUP and DRAIN (`userland/capsule_payment`, `userland/nonos_nox_meter`); settle SETTLE, op 10, and CHANNEL_STATE (`capsule_nox_settle`); the drain of the installer before a paid install (`userland/capsule_installer/README.md`); kinds 13 to 16, views 10 to 14. |
| Contract | Covered: `NoxWorkSettlement.vy`, modules `settle_channels.vy` (`open`, `topUp`, `settle`, `close`), `settle_channel_views.vy`, `channel_vouchers.vy` (domain "NONOS Settlement", version 1, as `nonos_nox_config` names it). |
| NOX flows | The payer deposits into the settlement on `open` and `topUp`. Each `settle` pays the excess of the cumulative total of a voucher over what is already settled, never above the deposit, with the same 10% fee and split, the payee weighted in the creator pool. After expiry plus `GRACE` (1 day), `close` credits the rest to the reclaim address of the payer. |
| Trust | The payer trusts the payee to serve while vouchers arrive; the payee trusts nothing but the deposit. A replayed or reordered voucher pays nothing (`nox/vyper/README.md`). The OS has no payee side for vouchers yet (`docs/proposals/nox-marketplace.md`, attested sessions). |

No admin, no upgrade. Fixed at deployment: as for piece 2. Constants:
`GRACE` 1 day, at most 64 vouchers per `settle`.

## 4. Escrowed orders, contests, bounties and juries

| | |
|---|---|
| Purpose | A purchase held until the buyer confirms or the window passes, with a contest judged by five bonded machines; bounties whose hidden tests a jury re-runs; challenges to a listing claimed score. Proof work, the first listing kind the marketplace proposal chose (decision of 2026-11-23), fits here: an escrowed sale of a proof, contested when it does not verify. |
| Called by | Kinds 22 to 26 and 29 through the wallet (`capsule_wallet_nonos/src/wallet/intent/`); the bounty board and jury hall feed (`settle_proto/src/market/settle.rs`, `jury.rs`; `abi/market_feed.md`); `nonos_nox_work` (`claimBounty`, `buyEscrowed`). |
| Contract | Covered: `NoxWorkSettlement.vy` (`buyEscrowed`, `confirm`, `collect`, `contest`, `challengeScore`, `post`, `claimBounty`, `openVault`, `lapseBounty`, `onVerdict`) and `NoxJury.vy` (`draw`, `commitVote`, `revealVote`, `resolve`, `appeal`, `finalize`, `withdrawCredit`). Which listing `kind` value means proof work is not fixed in the repository. |
| NOX flows | `buyEscrowed` holds the price; `confirm` by the buyer, or `collect` by anyone after 3 days, pays it with the 10% fee and split. `contest` pulls the jury fee from the buyer: if the delivery holds, the seller is paid; if not, the buyer is refunded and the bond of the seller is slashed, half to the buyer as prover. A score challenge pulls the jury fee and a deposit equal to the stake of the listing. A bounty poster pulls the reward and jury fee; the owner of the earliest passing claim is paid the reward less the 10% fee and split; an unmet bounty returns the reward. The jury fee is shared equally by the majority jurors, the remainder to the team address; a failed jury refunds it. An appeal pulls five seat locks. |
| Trust | The majority of five drawn jurors re-runs the evidence honestly; seats follow warmed bond (`threat-model.md`). The re-runs on the OS side are open (row E-3 in `docs/release/0.9.4/privacy.md`). |

No admin, no upgrade. Fixed at deployment: settlement as for piece 2; the
the bond of the jury, settlement and up to four client contracts. Constants:
delivery window 3 days, at most 8 claims per bounty, reveal window at
least 1 day, appeal window 2 days, five seats, appeal deposit five seat
locks.

## 5. Release attestation

| | |
|---|---|
| Purpose | A release digest counts once bonded machines that rebuilt it have attested it and no challenge stands. The bond accepts registrations only on such releases after the genesis period. |
| Called by | Kind 30 (`settle_proto/src/kinds.rs`), encoded by `userland/nonos_nox_work/src/v12_calls.rs`; the wallet names the contract (`capsule_wallet_nonos/src/wallet/intent/text.rs`). No OS updater reads `reproduced` today: updates trust the release signer and the rollback floor (`docs/roadmap/updates.md`). |
| Contract | Covered: `nox/vyper/src/NoxReleaseRegistry.vy` (`publish`, `attest`, `releaseLock`, `challenge`, `reproduced`, `withdrawCredit`). |
| NOX flows | An attester locks bond behind the digest. A challenger pulls the jury fee and a stake. If the release reproduces, the stake goes to the attesters' owners; if not, the stake returns and each attester is slashed, half of each bond to the challenger; the jury fee goes to the majority jurors; a failed jury refunds both. |
| Trust | Attesters really rebuilt the release; a challenge reaches a jury within the 7-day window. |

No admin, no upgrade. Fixed at deployment: bond, jury, treasury, jury fee,
challenge stake. Constants: three attesters, at most nine, 7-day window.

## 6. Encrypted package escrow, chunk disputes and refunds

| | |
|---|---|
| Purpose | Sell a package whose bytes stay encrypted until paid: the buyer funds an order against committed chunk and cipher roots, the seller reveals the key on chain, and a chunk that fails its hash is disputed and refunded with no jury. This is the Escrow of the OS settle mode, and its only refund path that the buyer starts alone. |
| Called by | Kinds 9 to 12 and 18, views 20 to 27 (`settle_proto`); the order flow of the wallet (`capsule_wallet_nonos/src/wallet/order/`: `escrow_*.rs`, `dispute.rs`, `refund.rs`, `deposit_pinned.rs`); the buyer, seller and installer derivations in `userland/nonos_nox_chunks`; the pin of the installer (`userland/capsule_linux/src/linux/install/escrow_pin.rs`, `escrow_check.rs`); the seller agent `escrow-serve` (`nonos-mk/src/commands/escrow_serve.rs`); constants in `userland/nonos_nox_config/src/escrow.rs`. |
| Contract | New contract needed, proposed name `NoxChunkEscrow`, in the OS `Escrow` slot under the EIP-712 domain "NONOS Escrow", version 1, with a proposed `NoxDepositForwarder` (the EIP-1167 clone the escrow deploys by CREATE2 with salt `orderId`, so an order can be funded from a fresh address such as a Shield withdrawal). Calls the OS already encodes: `fund(T)`, `fundFrom(T,uint256)`, `dispute(T,uint64,bytes,bytes32,bytes32[],bytes32[])`, `refund(T,address,bytes32)`, `release(T)`, `withdrawCredit(address)`, and the seller `deliver`, with T the fourteen-word `OrderTerms` of `nonos_nox_chunks/src/terms.rs`; views `orderOf`, `depositAddress`, `credit`, `MAX_DELIVERY`, `DISPUTE_WINDOW`, `FORWARDER_INITCODE_HASH`, `feeBps`, `eip712Domain`. No source for it exists in `nox/vyper` or `nox/package`. |
| NOX flows (proposed) | The buyer, or the deposit address, pays the order amount into the escrow on `fund` or `fundFrom`, and the escrow locks a stake at least equal to the price in the machine bond of the seller (the market already refuses an escrow listing priced above its bond, `marketplace_abi/src/verdict/bond.rs`). The operator of the seller calls `deliver` with the key before the delivery deadline. After the dispute window, `release` by anyone pays the payee the amount less the 10% fee, split 30/20/50 as in piece 2. A valid `dispute` refunds the whole amount to the committed `refundTo` and slashes the bond of the seller through `slashFor`, half to the disputer. No delivery by the deadline: `refund` returns the whole amount to `refundTo`. No fee is taken on a refund. Payouts are credits, pulled. |
| Trust | None beyond the code for the chunk check: the dispute recomputes the keystream, the chunk leaf and both Merkle paths on chain. The buyer trusts that a package whose every chunk matches its hash is the package the signed release describes; the publisher signature of the release covers `chunk_root` and `content_len`. |

No admin, no upgrade. Fixed at deployment (proposed): token, machine bond,
team address, held-funds cap start and ceiling, the forwarder initcode
hash. Constants: `MAX_DELIVERY` 7 days and `DISPUTE_WINDOW` 3 days, which
must equal `nonos_nox_config` (settle refuses a contract whose values
differ); the 10% fee and split; 1,024-byte chunks.

Open: the escrow must be one of the client contracts of the bond to lock and
slash, and the bond takes its clients at construction. The proposal
replaces the ListingBond of the OS (kinds 2 to 5, views 30 to 36) with
`NoxMachineBond`, as `docs/roadmap/world.md` already does for publishers,
and lets the operator of the machine act as delivery agent; this changes the
the Listing acts of the wallet. Whether the escrow keeps its own creator and work
pools or forwards its fee into the settlement is not settled; the
proposal keeps its own, reusing `settle_ledger.vy`, `settle_pools.vy` and
`fee_split.vy`.

## 7. Release publication, updates and withdrawal

| | |
|---|---|
| Purpose | Each release a publisher offers, its hash and the URI of its signed release document, recorded on chain so any machine can find new releases and withdrawn ones without the single catalogue operator key the market trusts today. This is the on-chain half of the Agora index (row DC-4) and the only on-chain revocation of an app release the OS reads. |
| Called by | Wallet publish and withdraw, kinds 6 and 7 (`capsule_wallet_nonos/src/wallet/intent/entry_release.rs`, `call.rs`); settle LISTING, op 11, which reads `Published` and `Withdrawn` logs and never returns a withdrawn release (`capsule_nox_settle/src/handlers/listing.rs`, `settle_proto/src/registry_log.rs`, `registry_topics.rs`); view 40 `releaseOf`; the release document format (`userland/marketplace_abi/src/codec/release_document.rs`). The market today trusts one operator key, `TRUSTED_OPERATORS` (`capsule_market/src/bootstrap_trust/keys.rs`). |
| Contract | New contract needed, proposed name `NoxListingRegistry`, in the `ListingRegistry` slot under the domain "NONOS Listing", version 1. Calls the OS encodes: `publish(bytes32 publisherKey, bytes32 appIdHash, bytes32 releaseId, bytes32 releaseHash, bytes32 bondId, string uri)`, `withdraw(bytes32 listingId, bytes32 releaseId)`; events `Published(bytes32,bytes32,bytes32,bytes32,string)` with listing id, release id and bond id indexed, and `Withdrawn(bytes32,bytes32)`. |
| NOX flows | None. No approve names this contract as spender (`capsule_nox_settle` admits only the settlement, escrow and bond). |
| Trust (proposed) | The EVM has no Ed25519 or ML-DSA-65 precompile, so the contract cannot check the release signature of the publisher; machines check it offline, as the market does now. The contract records the sender: `publish` requires `bondId` to be an active machine whose operator is the caller, and `withdraw` requires the same operator. A third party can publish rows naming the key of another publisher, so readers accept a row only when its `bondId` is the bond the publisher-signed commerce block names, and its `releaseHash` matches a document signed by that publisher. |

No admin, no upgrade. Fixed at deployment (proposed): the machine bond.
Constants: the maximum URI length, equal to the OS `MAX_URL`.

Open: the proposal takes `bondId` to be the machine id; the OS derives
`bond_id` with its own tag in `marketplace_abi/src/ids`. A withdrawal by
anyone other than the publisher (for example after the machine is slashed)
is not proposed; readers can drop rows of an inactive bond themselves.
Under Work, updates and revocation need no registry (piece 2); this piece
serves the Listing market and a catalogue with no operator key.

## 8. Proof anchors

| | |
|---|---|
| Purpose | Record that a 32-byte hash existed by a given block, under a kind and a scope: a release proof anchors, and later the root of a device registrar per epoch. |
| Called by | Wallet anchor act, kind 8, one kind-1 anchor per `proof_anchors` word of a schema 3 release (`capsule_wallet_nonos/src/wallet/intent/entry_release.rs`); view 50 `anchoredAt(bytes32,uint8,bytes32)`; registrar roots in `docs/proposals/nox-marketplace-seller-enrollment.md`. |
| Contract | New contract needed, proposed name `NoxProofAnchor`, in the `ProofAnchor` slot: `anchor(bytes32 anchor, uint8 kind, bytes32 scope)` and `anchoredAt`. |
| NOX flows | None. |
| Trust (proposed) | Anyone may anchor. The first anchoring of a triple is kept and later ones change nothing. An anchor proves the hash existed by that block, not who made it; the event names the sender for readers who need it. |

No admin, no upgrade. Fixed at deployment: nothing. Constants: the kinds
in use (1, release proof anchor), each further kind a new deployment.

## 9. Proof bounties

| | |
|---|---|
| Purpose | A poster pays for a proof of a named Lean statement; bonded machines commit and reveal proofs; a jury checks every revealed proof, with the hidden test vault sealed to the drawn jurors' X25519 keys. |
| Called by | Kind 31 (`settle_proto/src/kinds.rs`), encoded by `nonos_nox_work/src/v12_calls.rs` and `sealed.rs`; the vault wraps in `nonos_nox_chunks/src/vault_wrap.rs`; the bounty board feed `Posted`, `Won` and `Unmet` (`settle_proto/src/market/proof.rs`). |
| Contract | New contract needed: a Vyper port of the Solidity reference `nox/package/contracts/src/NoxProofBounty.sol` (spec `nox/package/contracts/spec/PROOF-BOUNTY.md`), proposed name `NoxProofBounty`, without its timelock, guardian, pause and `setJuryFee`. `settle_bounties.vy` covers a similar flow but has no commit-reveal of a proof hash, no seal keys and not the ABI or events the OS reads, and the settlement has no room for them. |
| NOX flows | `post` and `postSealed` pull the reward and the jury fee. Each claim locks one seat lock of the bond of the claimant until the bounty closes. The owner of the earliest passing claim is credited the reward; the majority jurors share the jury fee; no passing proof returns the reward to the poster; a failed jury returns both; an unsealed panel pays the revealed claimants. Proposed and not in the reference: take the 10% fee from a won reward, split 30/20/50, as `settle_bounty_close.vy` does. |
| Trust | The majority of five jurors checks the proofs honestly off chain; a claimant whose proof fails is not slashed. |

No admin, no upgrade. Fixed at deployment (proposed): token, bond, jury,
team address, jury fee. Constants: at most 8 claims, reveal window at
least 1 day, `WRAP_LEN` 80, five seats.

## 10. Private payments and meter funding

| | |
|---|---|
| Purpose | Private NOX transfers with one proof and one transaction, and the source the meter is funded from without linking the address of the user. |
| Called by | `userland/capsule_shield` and `userland/shield_core` through the shield screens of the wallet; the CLAIM of the meter, op 16, which calls `claim(uint64,address)` and reads `claimable` (view 60) and `amountPolicy` (view 61) on the Sepolia pool and its AmountPolicy (views 70 to 75). |
| Contract | Covered on chain by `nox/vyper/src/NoxShieldPool.vy` (`settle`, `claim`, `owed`, `spent`, `root`), whose transfer proof and verifier in NON-OS/STARKs are not built (`docs/security/private-transfers.md`). The OS speaks the ABI of the Sepolia pool, which differs (`claim(uint64,address)` against `claim(address,address)`, an AmountPolicy the Vyper pool does not have), so the OS needs a port, not a new contract. |
| NOX flows | the deposit of the sender enters the pool on `settle`; the amount is paid to the counterparty, or credited when the payment fails and claimed later; the fee and tip go in ETH to the payee the submitter names. No NOX fee split. Amounts are whole multiples of 10^9 base units. |
| Trust | The verifier pinned by code hash is sound; no contract moves funds on a verifier below 100 provable bits (SC-7). |

No admin, no upgrade. Fixed at deployment: the verifier and its code hash,
the token. Constants: the root of the empty tree, `PROOF_MAX` 16,384 bytes.

## Later, not needed by OS code today

- Registrar bonds and roots for seller enrollment
  (`docs/proposals/nox-marketplace-seller-enrollment.md`). Roots would be
  anchored in `NoxProofAnchor` under a new kind and registrars bonded in
  `NoxMachineBond`; the slashing condition, a transcript leaf with no valid
  EK chain, needs either a jury subject kind or EK certificate checks on
  chain. Needed before attested sessions and sealed runs, not before proof
  work.
- Anonymous membership: a private bonded leaf and a per-context tag
  (`formal/Formal/Nox/Anon.lean`, row E-7a). Blocked on a circuit not
  started and on a verifier at 100 provable bits.

## Searched, no on-chain piece needed

- City visits and naming. `userland/city_agora` exchanges `Hello` frames
  carrying a self-chosen name over Nym, and a peer is known by the SHA-256
  of its Nym address. No OS code reads a name from a chain. Publisher
  admission to the public map reads only `NoxMachineBond.isActive`
  (piece 1).
- The bot. `docs/roadmap/bot.md` and rows BOT1 to BOT20 involve no payment
  or escrow; work is claimed by a GitHub comment. Agents from other machines
  "are paid in NOX only on proof" (`docs/roadmap/agents.md`), which pieces 4
  and 9 serve.
- Capsule signing roots and publisher key revocation. The trust anchor
  policy, with its lists of revoked certificate serials, NØNOS ids and
  publisher key ids, is baked into the kernel image and nothing loads a list
  at run time (`docs/security/boot-chain-and-signatures.md`); developer
  roots are enrolled on the machine (`src/security/dev_roots/enrol.rs`).
  The spawn path reads no chain, and row DC-9 allows no key holder but the
  release signer. No contract is proposed.
- NOX staking. The wallet reads an existing staking contract behind a proxy
  (`capsule_wallet_nonos/src/wallet/nox/staking.rs`), outside this set.
- The retired ReceiptSettlement (`abi/nox_receipt.schema.json`) and the
  unlinked `nonos_nox_license` and `nonos_nox_broker`, whose uses pieces 2
  and 3 now serve.

## Build plan

Order:

1. ABI parity for the existing set: the renames and views in "OS and
   Vyper ABI differences", the parity test, and the move of disputes and
   bounties out of `NoxWorkSettlement` if the views do not fit under
   EIP-170.
2. `NoxChunkEscrow` and `NoxDepositForwarder` (piece 6).
3. `NoxListingRegistry` (piece 7) and `NoxProofAnchor` (piece 8).
4. `NoxProofBounty` (piece 9).
5. The OS port to `NoxShieldPool` (piece 10), once its verifier exists.

`NoxMachineBond` takes at most three client contracts and `NoxJury` at
most four (one is `NoxReleaseRegistry`), each fixed at construction. The
escrow and the proof bounty both lock and slash bonds, and the proof bounty
opens juries, so both must be in `nox/vyper/tools/deploy_plan.py`
deployment, at predicted addresses, before the set is first deployed.
Adding one afterwards means a new bond, and every machine re-bonding.

Checks each new contract must pass before it joins the plan:

| Check | Escrow and forwarder | Listing registry | Proof anchor | Proof bounty |
|---|---|---|---|---|
| Unit tests (titanoboa, `nox/vyper/tests`) | every call and refusal; the dispute against vectors from `nonos_nox_chunks` | publish, withdraw, the operator rule, event layout read by `registry_log.rs` | first anchor kept | every row P1 to P25 of `PROOF-BOUNTY.md` |
| Differential | against the Rust derivations in `nonos_nox_chunks` (ids, roots, deposit address, calldata) | against `settle_proto` log readers | against `settle_proto` view 50 | against `NoxProofBounty.sol`, as `test_differential_jury.py` does |
| Stateful fuzz (`NOX_DEEP`, nightly slices) | balance equals credit plus held plus pooled, to the wei | yes | yes | balance equals held plus credit |
| halmos | `check_no_caller_changes_parameters`; the fee split held to `Fee.lean` | no-caller check | no-caller check | no-caller check |
| `check_no_privilege.py`, `check_reentrancy.py` | yes | yes | yes | yes |
| Slither | where its Vyper front end accepts 0.4.3; not run in this repository today | same | same | same |
| Aderyn | not applicable to Vyper; on the Solidity reference only | none | none | on `NoxProofBounty.sol` |
| Lean model | yes: ledger, solvency and refund conservation, beside `Ledger.lean` and `Solvency.lean` | `Deploy.lean` rows only | `Deploy.lean` rows only | yes: held and credit conservation |
| Size, gas | `test_size.py`; rows in `docs/gas.md` via `test_gas_table.py` | same | same | same |
| Deployment | added to `deploy_plan.py` and its self-check; `test_deploy_privilege.py`; `test_fork_market.py` on a mainnet fork | same | same | same |
| Reproducible build | `compiler.lock`, `tools/gen_bytecode.py --check`, runtime code hashes in the plan | same | same | same |

The stateful fuzzers echidna and medusa do not run Vyper 0.4.3 here
(`nox/vyper/README.md`), so the stateful titanoboa suites stand in for
them until they do.
