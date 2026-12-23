# OS features and their contracts

Each numbered piece below is a feature of the operating system that records
something or moves NOX on chain, with the contract in `nox/vyper/src` that
serves it. The token, the chain access of the OS, ABI differences and constants
are in [`os-contracts.md`](os-contracts.md).

## Parts

- [Package escrow, release publication and withdrawal (6 and 7)](os-features-packages.md)
- [Proof anchors and proof bounties (8 and 9)](os-features-proofs.md)

## 1. Machine bond and publisher admission

| | |
|---|---|
| Purpose | One TPM, one machine, with NOX locked behind everything it signs. A machine must be bonded to sell, attest, claim bounties or sit on a jury, and a publisher listings are admitted to other machines' maps only while its bond is active. |
| Called by | Kinds 27 and 28 (`capsule_wallet_nonos/src/wallet/publish/work_flow.rs`, `src/wallet/intent/`), encoded in `userland/nonos_nox_work`; `machineIdOf`, view 87, read for the endorsement key hash before a quote is bound and after a registration is sent (`nonos_nox_work/src/machine.rs`, `intent/landed_read.rs`), since a not-genuine TPM verdict moves a key to a fresh id; `machineOf`, view 81, read back before listing; map admission by `isActive`, view 31; the TPM challenge by kind 32 and `challengeOf`, view 88 (`settle_proto/src/kinds_work.rs`); the bond records of the market feed (`settle_proto/src/market/bond.rs`). |
| Contract | `NoxMachineBond.vy` with `NoxQuoteCheck.vy`. |
| NOX flows | The caller of `register` ([register](../../nox/vyper/src/bond_admit.vy#L111 "register")) pays at least the minimum bond into the bond contract. No fee is taken. A proven equivocation or contradiction, or a slash by the settlement, the registry or the TPM challenge on a verdict, takes the whole bond: half is credited to the prover, half is shared over active bond ([bond_slash.vy](../../nox/vyper/src/bond_slash.vy#L92 "half")), or burned when none is active. A juror that does not keep its seat forfeits up to one seat lock to those that did. `withdrawBond` ([withdrawBond](../../nox/vyper/src/bond_exit.vy#L115 "withdrawBond")) credits the bond `EXIT_DELAY` ([EXIT_DELAY](../../nox/vyper/src/bond_state.vy#L47 "EXIT_DELAY")) after `requestExit` ([requestExit](../../nox/vyper/src/bond_exit.vy#L91 "requestExit")). Every payout is a credit its holder withdraws. |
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
| NOX flows | On `list` ([list](../../nox/vyper/src/settle_listings.vy#L67 "list")), a stake of at least one seat lock is locked in the machine bond until delisting and every open order closes. On `buy` ([buy](../../nox/vyper/src/settle_orders.vy#L59 "buy")), the price moves from the buyer to the settlement and settles at once: the payout address is credited the price less the fee, and the fee is split into the team credit, the creator pool (weighted to the payout address) and the work pool. Pools are claimed per epoch. A free listing moves nothing. |
| Trust | The machine of the seller was active at listing and at purchase. The package is the same bytes for every buyer, so payment is the install gate, not encryption. A paid order has no refund call. |

Fixed at deployment: token, bond, jury, team address, held-funds cap start
and ceiling, jury fee. One purchase covers every release of a catalogue
entry, since the `contentHash` of the listing is the id of the entry. `delist` ([delist](../../nox/vyper/src/settle_listings.vy#L97 "delist")) stops
new purchases; existing orders stand.

## 3. Pay-per-use channels

| | |
|---|---|
| Purpose | A prefunded channel from the meter to a payee, settled with signed cumulative vouchers: per call, per second, per byte. |
| Called by | The OPEN, TOPUP and DRAIN of the meter; settle SETTLE, op 10, and CHANNEL_STATE; the drain by the installer before a paid install (`userland/capsule_installer/README.md`); kinds 13 to 16, views 10 to 14. |
| Contract | `NoxWorkSettlement.vy`: `settle_channels.vy`, `settle_channel_views.vy`, `channel_vouchers.vy` (domain "NONOS Settlement", version 1, [eip712_sig.vy](../../nox/vyper/src/eip712_sig.vy#L17 "NONOS Settlement")). |
| NOX flows | The payer deposits on `open` ([open](../../nox/vyper/src/settle_channels.vy#L71 "open")) and `topUp` ([topUp](../../nox/vyper/src/settle_channels.vy#L106 "topUp")). Each `settle` ([settle](../../nox/vyper/src/settle_channels.vy#L124 "settle")) pays the excess of the cumulative total of a voucher over what is already settled, never above the deposit, less the fee, the payee weighted in the creator pool. After expiry plus `GRACE`, `close` ([close](../../nox/vyper/src/settle_channels.vy#L154 "close")) credits the rest to the reclaim address. |
| Trust | The payer trusts the payee to serve while vouchers arrive; the payee trusts the deposit. A replayed or reordered voucher pays nothing. The OS has no payee side for vouchers. |

## 4. Escrowed orders, contests, bounties and juries

| | |
|---|---|
| Purpose | A purchase held until the buyer confirms or the window passes, with a contest judged by a jury; bounties whose hidden tests a jury re-runs; challenges to the claimed score of a listing. |
| Called by | Kinds 22 to 26 and 29 through the wallet; the market feed (`settle_proto/src/market/settle.rs`, `jury.rs`; `abi/market_feed.md`); `nonos_nox_work` (`claimBounty`, `buyEscrowed`). |
| Contract | `NoxWorkSettlement.vy` (`settle_orders.vy`, `settle_disputes.vy`, `settle_bounties.vy`, `settle_bounty_close.vy`) and `NoxJury.vy`. No listing `kind` value is defined for proof work. |
| NOX flows | `buyEscrowed` ([buyEscrowed](../../nox/vyper/src/settle_orders.vy#L81 "buyEscrowed")) holds the price; `confirm` ([confirm](../../nox/vyper/src/settle_orders.vy#L104 "confirm")) by the buyer, or `collect` ([collect](../../nox/vyper/src/settle_orders.vy#L118 "collect")) by anyone after `DELIVERY_WINDOW`, pays it less the fee. `contest` ([contest](../../nox/vyper/src/settle_disputes.vy#L82 "contest")) pulls the jury fee from the buyer: if the delivery holds, the seller is paid; if not, the buyer is refunded and the bond of the seller is slashed, half to the buyer; if the jury fails, the buyer is refunded and the fee returned. A score challenge pulls the jury fee and a deposit equal to the stake of the listing: if the score holds, the deposit goes to the payout address of the listing; if not, it returns to the challenger and the seller is slashed for the challenger. A bounty poster pays the reward and the jury fee; the owner of the earliest passing claim is paid the reward less the fee; an unmet bounty returns the reward. The jury fee is shared by the majority jurors; the remainder is sent to the unspendable 0x...dEaD address ([DEAD](../../nox/vyper/src/settle_disputes.vy#L55 "DEAD")) (the supply is not reduced, unlike the T1 burns). An appeal pulls `APPEAL_SEATS` seat locks ([APPEAL_SEATS](../../nox/vyper/src/jury_state.vy#L30 "APPEAL_SEATS")). |
| Trust | The majority of the drawn jurors re-runs the evidence honestly; seats follow warmed bond. |

## 5. Release attestation

| | |
|---|---|
| Purpose | Anyone anchors a release source and recipe with the digest it claims ([publish](../../nox/vyper/src/registry_anchors.vy#L41 "publish")). A digest counts once a jury upheld it, or once `QUORUM` ([QUORUM](../../nox/vyper/src/registry_state.vy#L24 "QUORUM")), 3, bonded machines attested it and every attestation window passed unchallenged; a challenge of a digest that already counted stops it only when a refutation lands ([reproduced](../../nox/vyper/src/registry_anchors.vy#L129 "reproduced")). The bond registers a machine on a release the registry reports reproduced, or, for `GENESIS_PERIOD` ([GENESIS_PERIOD](../../nox/vyper/src/bond_state.vy#L56 "GENESIS_PERIOD")), 180 days, after deployment, on a genesis release named with no anchor ([_accepted](../../nox/vyper/src/bond_state.vy#L212 "_accepted")). |
| Called by | Kind 30 (`publish`, `attest`, `challenge`, `releaseLock`, `withdrawCredit`; [kinds_work.rs](../../userland/settle_proto/src/kinds_work.rs#L80 "30")), with `attest` encoded by `userland/nonos_nox_work/src/v12_calls.rs`; the wallet names the contract (`capsule_wallet_nonos/src/wallet/intent/text.rs`). The market reads `reproduced`, view 90, and `claimOf`, view 91 ([views.rs](../../userland/settle_proto/src/views.rs#L89 "reproduced")), for each proof anchor word of a release and its package hash: the Marketplace card says whether the release was rebuilt elsewhere, and a release whose claim a jury refuted is withdrawn and not installed (`capsule_market/src/work/rebuilt.rs`, `capsule_market/src/install_ready/withdrawn.rs`, `capsule_app_store/src/store/rebuilt.rs`). No OS updater reads it. |
| Contract | `NoxReleaseRegistry.vy`: `registry_state.vy`, `registry_anchors.vy`, `registry_challenges.vy`. |
| NOX flows | The operator of a bonded machine attests ([attest](../../nox/vyper/src/registry_anchors.vy#L67 "attest")) and locks one seat lock of its bond for `WINDOW` ([WINDOW](../../nox/vyper/src/registry_state.vy#L20 "WINDOW")), 7 days; anyone releases the lock after the window while the digest is not under challenge ([releaseLock](../../nox/vyper/src/registry_anchors.vy#L106 "releaseLock")). A challenger of an open claim ([challenge](../../nox/vyper/src/registry_challenges.vy#L51 "challenge")) pays the jury fee and the stake, and the jury panel excludes the attesters. If the digest reproduces, the stake is split over the owners of the attesters; if not, the stake is credited back and each attester still bonded is slashed for the challenger. The jury fee is split over the owners of the jurors who voted with the outcome. A failed jury credits the stake back, burns the fee and reopens the claim ([onVerdict](../../nox/vyper/src/registry_challenges.vy#L96 "onVerdict")). Every remainder of a split is burned. |
| Trust | Attesters rebuilt the release; a challenge reaches a jury within `WINDOW`. |

Fixed at deployment: bond, jury, jury fee, challenge stake ([registry_state.vy](../../nox/vyper/src/registry_state.vy#L74-L77 "juryFee")).

## 10. Private payments and meter funding

| | |
|---|---|
| Purpose | Private NOX transfers with one proof and one transaction, and the source the meter is funded from. |
| Called by | `userland/capsule_shield` and `userland/shield_core`; the CLAIM of the meter, op 16, against the ABI of the older Sepolia pool (kind 20, views 60, 61 and 70 to 75), which development images alone name. |
| Contract | `NoxShieldPool.vy` (`settle`, `claim`, `owed`, `spent`, `root`; [settle](../../nox/vyper/src/NoxShieldPool.vy#L59 "settle"), [claim](../../nox/vyper/src/NoxShieldPool.vy#L127 "claim"), [exports](../../nox/vyper/src/NoxShieldPool.vy#L25 "exports")). Its transfer proof and verifier are not built (`docs/security/private-transfers.md`). |
| NOX flows | The deposit of the sender enters the pool on `settle`; the amount is paid to the counterparty, or credited when the payment fails and claimed later; the fee and tip are paid in ETH to the payee the submitter names. No NOX fee split. Amounts are multiples of `UNIT` ([UNIT](../../nox/vyper/src/shield_record.vy#L21 "UNIT")). |
| Trust | The verifier pinned by code hash is sound; no contract moves funds on a verifier below `FUNDS_THRESHOLD_BITS` ([RELEASES_FUNDS](../../nox/vyper/src/NoxV4Verifier.vy#L35 "RELEASES_FUNDS")). |

## OS features with no on-chain piece

- City visits and naming: `userland/city_agora` exchanges `Hello` frames ([encode.rs](../../userland/city_agora/src/encode.rs#L31 "Hello"))
  over Nym, and a peer is known by the SHA-256 of its Nym address.
- Capsule signing roots and publisher key revocation: the trust anchor
  policy is built into the kernel image
  (`docs/security/boot-chain-and-signatures.md`).
- NOX staking: the wallet reads a staking contract behind a proxy
  ([staking.rs](../../userland/capsule_wallet_nonos/src/wallet/nox/mod.rs#L27 "staking")), outside this set.
