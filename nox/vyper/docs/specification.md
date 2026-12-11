# Specification

This page states what each contract in `nox/vyper/src` does: its purpose,
state, external functions, events, revert reasons and constants. The code
is the authority; the Lean modules in `formal/Formal/Nox` state the fee,
cap, ledger, reward and jury rules the code implements. Every contract is
compiled with Vyper 0.4.3, pinned by wheel hash in `compiler.lock`.

## Rules common to every contract

- No owner, admin, guardian, pause, proxy, setter, `selfdestruct` or
  delegate call. Every parameter is a constant or a constructor immutable,
  and no function changes a pairing after construction.
- Payouts are pulled. A contract credits an address, and only that address
  withdraws its credit, to any recipient it names.
- Every external function that reaches an external call other than a
  static call is `@nonreentrant`.
- Token movements go through `src/nox_flow.vy`. `pull` and `send` refuse a
  zero amount (`"zero amount"`), a call returning false (`"transfer
  failed"`) and any transfer whose balance change differs from the amount
  (`"fee charged"`). A token returning no value is accepted.
- Every failure is an `assert` with a reason string, listed per contract
  below.

The constants in the tables below are those of the source files; `grep
-nE "^[A-Z_0-9]+: (public\()?constant" src/*.vy` lists every one.

## The set

`tools/deploy_plan.py` deploys seven contracts in this order, each
constructor checking its pairing with the others. `NoxShieldPool` is
deployed on its own by `tools/shield_plan.py`.

| # | Contract | Holds | Constructor checks |
|---|---|---|---|
| 1 | `NoxV4Openings` | nothing | none |
| 2 | `NoxV4Verifier` | nothing | the code hash of the openings contract equals `OPENINGS_CODEHASH` |
| 3 | `NoxQuoteCheck` | nothing | none |
| 4 | `NoxMachineBond` | machine bonds, slash shares, credit | the code hash of the quote check equals `QUOTE_CHECK_CODEHASH`; nonzero addresses; `0 < cap_start <= cap_ceiling`; at least one enrolment root |
| 5 | `NoxWorkSettlement` | held payments, fee pools, credit | the bond names this contract as its settlement and the given jury as its jury |
| 6 | `NoxJury` | appeal deposits, credit | the bond names this contract as its jury and the given settlement; each client is a client of the bond |
| 7 | `NoxReleaseRegistry` | challenge fees and stakes, credit | the bond names this contract as a client; nonzero treasury |

The bond is deployed before the settlement, jury and registry, so its
constructor takes their addresses as predicted from the nonces of the deployer.
`formal/Formal/Nox/Deploy.lean` lists every state-changing function with
who may call it and every call between contracts;
`tests/test_deploy_privilege.py` holds that table to the compiled ABI.

## NoxV4Openings

Purpose: the Merkle openings and radix-8 FRI folds of a `nox_verify` v4
attestation proof that `NoxV4Verifier` has decoded. No state.

| Function | Effect |
|---|---|
| `check(proof, L, old_base, folds, positions) -> bool` (view) | Rebases the layout `L` to the calldata of this call, checks every opened value under its root (`v4_trees.vy`, `v4_merkle.vy`) and every fold to the final polynomial (`v4_fri.vy`). Returns True or reverts. |

Reverts: `"shape"` (widths or counts other than those of the statement),
`"merkle"`, `"fri"`. Constant: `PERIODIC_ROOT`.

## NoxV4Verifier

Purpose: verifies a format-7 proof of the v4 attestation statement as
`nox_verify::verify` does (NON-OS/STARKs at commit a41bb8bb0dac). No state.

| Function | Effect |
|---|---|
| `verify(proof, words, program) -> bool` (view) | Checks the 40-byte header, the nine public words, the decoding, the transcript and its grinds, the composition at z from the program image, and the DEEP check, then calls `NoxV4Openings.check`. Returns True or reverts. |
| `openings()`, `PROVABLE_BITS()`, `FUNDS_THRESHOLD_BITS()`, `RELEASES_FUNDS()` (view) | The paired openings contract and the constants below. |

Reverts: `"length"` (proof under 40 bytes or over 131,072, image not
3,780 bytes), `"header"`, `"publics"`, `"encoding"`, `"shape"`,
`"grind"`, `"draw"`, `"program"` (image keccak256 other than
`PROGRAM_HASH`), `"compose"`, `"deep"`, `"openings"`, and the openings
the reasons of the contract.

| Constant | Value |
|---|---|
| `PROVABLE_BITS` | 78 |
| `FUNDS_THRESHOLD_BITS` | 100 |
| `RELEASES_FUNDS` | `PROVABLE_BITS >= FUNDS_THRESHOLD_BITS`, so False |
| field | Goldilocks, p = 2^64 - 2^32 + 1 |
| queries, FRI layers, final polynomial | 26, 3 (radix 8), 256 coefficients |

The values are read from the source: `grep -nE
"PROVABLE_BITS|FUNDS_THRESHOLD|N_Q|N_LAYERS|N_FINAL" src/NoxV4Verifier.vy
src/v4_transcript.vy`. No contract in the set calls the verifier, and no
funds move on its answer.

## NoxQuoteCheck

Purpose: the TPM quote check the machine bond calls. No state; the bond
accepts only the contract whose runtime code hashes to
`QUOTE_CHECK_CODEHASH`.

| Function | Effect |
|---|---|
| `check(akX, akY, release, challenge, posture, quote, sigR, sigS) -> bool` (view) | Requires a confined DMA posture; folds the challenge and posture into the qualifying data with BLAKE3; parses the quote; requires its extraData to equal that value and its PCR selection and digest to hash to the image id `release`; verifies the P-256 signature over SHA-256 of the quote through P256VERIFY (EIP-7951, address `0x100`). Returns True or reverts. |

The posture is confined when `dmaVendor` is 1 to 4 (VT-d, AMD-Vi, SMMUv3,
DART), `dmaEnforcing` is true, and `unconfinedGrants` and
`identityDevices` are zero. The qualifying data is BLAKE3 of
`"nonos.attest.bind.v4" || challenge || registryRoot || releaseSet ||
dmaVendor (1 byte) || dmaEnforcing (1 byte) || unconfinedGrants (4 bytes,
big endian) || identityDevices (4 bytes, big endian)`, the layout of the
kernel `src/security/attest_doc/binding.rs`. The image id is
`keccak256(abi_encode(keccak256("NONOS.nox.image.v1"), sha256(PCR
selection), PCR digest))`.

Reverts: `"dma not confined"`, `"quote"` (layout, length, extraData or
image), `"quote signature"`, `"too long"` (BLAKE3 input over 1,024
bytes). On a chain without P256VERIFY every quote is refused.

## NoxMachineBond

Purpose: one TPM, one machine. A machine registers on a checked quote
while running a release that counts, and bonds $NOX behind every statement
its operator signs.

State: per machine (`Machine`): operator, owner, draw slot, attestation
count, status (`UNREGISTERED`, `ACTIVE`, `EXITING`, `CLOSED`, `SLASHED`),
exit time, attestation key, current release, bond, locked amount, reward
debt. Per attestation: the release and the registry anchor named. Totals:
`totalBonded`, `totalActiveBond`, `accRewardPerBond`, `reserved`,
`undistributed`, `credit`, `totalCredit`, the warming bond and its time,
and the draw tree (`bond_draw.vy`, a Fenwick tree over 2^20 slots).
Immutables: token, treasury, settlement, jury, registry, quote check, up
to three further clients, up to four enrolment roots, up to four genesis
releases, `minBond`, the deployment time, the cap start and ceiling.

A machine id is `keccak256(abi_encode(keccak256("NONOS.nox.machine.v1"),
ekHash))`. A release id is `keccak256(abi_encode(keccak256("NONOS.nox.release.v1"),
image id, releaseSet))`, so a capsule set missing, extra or changed is
another release. A release counts when the registry `reproduced(anchor,
release)` is true, or, named with a zero anchor, when it is a genesis
release and fewer than 180 days have passed since deployment.

| Function | Caller | Effect |
|---|---|---|
| `register(r, posture, quote, sigR, sigS, enrolProof, amount) -> bytes32` | anyone | Requires nonzero operator and owner, an unregistered machine, an attestation key whose leaf reaches an enrolment root by a sorted-pair Merkle proof of at most 32 nodes, `amount >= minBond`, room under the cap, a solvent bond, a release that counts, and a quote that answers `sha256(abi_encode(keccak256("NONOS.nox.quote.v1"), chain id, bond, machine id, operator, refBlock, blockhash(refBlock)))` with `refBlock` one of the last 256 blocks. Assigns the next draw slot and pulls `amount`. |
| `reattest(machineId, image, anchorId, refBlock, posture, quote, sigR, sigS)` | operator | Records a new attestation on a fresh quote and makes its release current. |
| `topUpBond(machineId, amount)` | anyone | Adds to the bond of an active machine after harvesting its share; requires room under the cap and a solvent bond. |
| `warm(machineId)` | anyone | Moves warming bond into the draw 7 days after it was added. |
| `requestExit(machineId)` | owner | Harvests, takes the bond out of the draw and the reward base, starts the 21-day exit. |
| `withdrawBond(machineId)` | owner | After the exit time, with nothing locked, closes the machine and credits its bond. |
| `claimRewards(machineId)` | anyone | Moves the pending slash share to the credit of the owner. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |
| `proveEquivocation(a, sigA, b, sigB)` | anyone | Two signed statements with equal machine, kind, subject and seq and different bodies: slashes the machine, half to the caller. |
| `proveContradiction(s, sig)` | anyone | A signed statement naming an attestation the machine never made, or a release other than the one that attestation recorded: slashes the machine, half to the caller. |
| `slashFor(machineId, prover) -> uint256` | settlement or a client | Slashes on a verdict the caller received, half to `prover`. |
| `forfeit(losers, each, winners) -> uint256` | jury | Takes up to `each` from the free bond of each loser, shares the total equally over `winners`, and distributes the remainder. |
| `lock(machineId, amount)` | settlement, jury or a client | Locks more of the bond of an active machine; the locked total may not exceed the bond. |
| `unlock(machineId, amount)` | settlement, jury or a client | Releases locked bond; does nothing for a slashed machine. |

Views: `verifyStatement`, `solvent`, `machineOf`, `isActive` (active and
the release of the latest attestation still counts), `isClient`, `freeBond`,
`ownerOf`, `operatorOf`, `seatLock` (`minBond // 10`), `drawWeight`,
`sample`, `pendingRewards`, and the getters of the state above.

Statements are EIP-712 typed data under the domain name `"NONOS Bond"`,
version `"1"`, this chain and this contract: `Statement(bytes32
machineId,uint8 kind,bytes32 subject,uint64 seq,bytes32 body,bytes32
release,uint32 attestation)`. A signature is 65 bytes; an s above n/2 or a
v other than 27 or 28 is refused.

Events: `Registered`, `PostureAttested` (with every attestation),
`Reattested`, `BondChanged`, `ExitRequested`, `BondWithdrawn`,
`CreditWithdrawn`, `Slashed` (reason 1 equivocation, 2 contradiction, 3
`slashFor`), `Forfeited`.

Reverts: `"zero address"`, `"zero release"`, `"bad parameters"`, `"no
roots"`, `"quote check"`, `"already registered"`, `"not enrolled"`,
`"bond too small"`, `"over cap"`, `"insolvent"`, `"release not live"`,
`"stale ref block"`, `"unknown machine"`, `"not operator"`, `"not
owner"`, `"not active"`, `"not exiting"`, `"exit pending"`, `"still
locked"`, `"nothing warming"`, `"not warm"`, `"nothing to withdraw"`,
`"bad signature"`, `"not lying"`, `"nothing to slash"`, `"not slasher"`,
`"not locker"` (also the jury-only check of `forfeit`), `"slot"`,
`"target"`, and the reasons of NoxQuoteCheck.

| Constant | Value |
|---|---|
| `EXIT_DELAY` | 21 days |
| `WARMUP` | 7 days |
| `GENESIS_PERIOD` | 180 days |
| clients, enrolment roots, genesis releases | at most 4 each (the registry is client 0) |
| draw tree | 2^20 slots |

## NoxWorkSettlement

Purpose: one escrow for what machines sell: listings, paid and escrowed
orders, pay-per-use channels, disputes and bounties, with a fixed fee.

State: `credit` and `total_credit`, `held` (escrowed payments, jury fees
and deposits), `pooled` (fee pools), per epoch and pool the pot and the
weights, listings, orders, channels, disputes and bounties. Immutables:
token, bond, jury, `team`, `genesis`, `cap_start`, `cap_ceiling`,
`juryFee`.

### Fee and ledger

Every payment that settles pays the payee the amount less a fee of
`amount // 10`. Of the fee, `fee * 3 // 10` is credited to `team`, `fee //
5` goes to the epoch creator pool and the rest to its work pool
(`src/fee_split.vy`). Held funds may never exceed `cap()`, which is
`min(cap_ceiling, cap_start * 2^years)` with `years` the whole years since
deployment. An epoch is 7 days from deployment.

| Function | Caller | Effect |
|---|---|---|
| `withdraw_credit(to)` | credit holder | Sends all of the credit of the caller. |
| `claim_pool(pool, epoch, to)` | weighted account | After the epoch ends, sends `pot * weight // total`; the last weight to claim takes what is left. Pool 1 is work, 2 is creators. |
| `roll_pool(pool, epoch)` | anyone | Moves an ended pool with no weight into the current epoch. |

### Listings and orders

A listing is created from a LISTING statement (kind 1) signed by an
the operator of active machine under its current release and newest
attestation; its id is `keccak256(abi_encode(keccak256("NONOS.nox.listing.v1"),
chain id, settlement, machine id, contentHash, salt))`. Its stake, at
least the seat lock of the bond, stays locked in the bond while the listing or
any order or challenge against it is open. Price models: 0 free, 1 paid,
2 per use, 3 escrowed; kinds 1 to 4.

| Function | Caller | Effect |
|---|---|---|
| `list(l, s, sig) -> bytes32` | anyone with the signed statement | Creates the listing and locks its stake. |
| `delist(lid)` | machine operator | Deactivates the listing; the stake is unlocked once nothing rests on it. |
| `buy(lid, max_price) -> bytes32` | anyone | Paid listing: pulls the price and settles it at once to the payout address. |
| `buyEscrowed(lid, max_price) -> bytes32` | anyone | Escrowed listing: holds the price for a 3-day delivery window. |
| `confirm(oid)` | buyer | Pays a held order. |
| `collect(oid)` | anyone | Pays a held order after its window. |
| `contest(oid)` | buyer | Within the window, pays the jury fee and opens a jury on the order, the machine of the listing excluded. |
| `challengeScore(lid) -> bytes32` | anyone | Pays the jury fee and a deposit equal to the stake of the listing and opens a jury on the claim hash of the listing. |

### Channels

| Function | Caller | Effect |
|---|---|---|
| `open(payee, lid, amount, expiry, reclaim_to) -> bytes32` | payer | Pulls a deposit; `expiry` must be more than a day ahead; a listing named must be an active per-use listing paying `payee`. |
| `topUp(cid, amount)` | anyone | Adds to the deposit before expiry. |
| `settle(vs, sigs)` | anyone | For up to 64 vouchers signed by their payers, pays the excess of the cumulative total of each voucher over what the channel has settled, less the fee; a valid voucher at or below the settled total is skipped. |
| `close(cid)` | anyone | One day after expiry, credits the unsettled rest to the reclaim address. |

Vouchers are EIP-712 typed data under the domain `"NONOS Settlement"`,
version `"1"`: `Voucher(bytes32 channelId,address payer,address
payee,bytes32 listingId,bytes32 unit,uint256 cumulative,uint64 seq,uint64
expiry,bytes32 usageRoot)`. A voucher is valid when its channel is open
and within expiry plus one day, its payer, payee, listing and expiry are
those of the channel, its cumulative total is at most the deposit, its unit is
those of the listing, and it recovers to the payer. `seq` and `usageRoot` are
signed and not checked: a settlement pays only the excess of the
cumulative total over what is already settled, so an old, repeated or
reordered voucher pays nothing whatever its `seq`.

### Disputes and bounties

| Function | Caller | Effect |
|---|---|---|
| `post(vault_commit, reward, claim_end, reveal_end) -> bytes32` | anyone | Pulls the reward and the jury fee; the reveal window must end at least a day after the claim window. The stake lock of each claim is the seat lock of the bond at posting. |
| `claimBounty(bid, s, sig)` | anyone with the signed statement | Before `claim_end`, records a CLAIM statement (kind 4, body the solution) of a machine not yet claiming, at most 8 claims, and locks its stake. |
| `openVault(bid, vault_hash, vault_key)` | poster | Between the two window ends, reveals the vault against the commitment; with no claims the pot returns to the poster, otherwise a jury opens with every claimant excluded. |
| `lapseBounty(bid)` | anyone | After `reveal_end` with the vault unopened, shares reward and jury fee equally among the claimants' owners (the first takes the remainder), or returns them to the poster with no claims. |
| `onVerdict(jid, outcome, failed, winners)` | jury | Applies a verdict, below. |

Verdicts. Bit 0 of an order or score outcome means the machine claim
holds; bit i of a bounty outcome marks claim i as passing.

| Subject | Holds or passing | Does not hold or none passing | Jury failed |
|---|---|---|---|
| contested order | seller paid less the fee | buyer refunded, machine slashed for the buyer | buyer refunded, fee refunded |
| score challenge | deposit to the listing payout | deposit back, machine slashed for the challenger, listing ended | fee and deposit refunded |
| bounty | reward to the owner of the earliest passing claim, less the fee | reward back to the poster | reward and fee back to the poster |

Unless the jury failed, the jury fee is shared equally by `winners` (the
owners of the jurors who voted with the verdict), each also gaining one
unit of weight in the work pool of the epoch; the remainder, or all of it with
no winner, is credited to `team`. A machine already slashed is not
slashed again; the verdict stands.

Views: `cap`, `epoch_now`, `pool_share`, `pool_claimed`, `listingOf`,
`orderOf`, `openNonce`, `channelOf`, `deposited`, `settled`, `expiryOf`,
`closed`, `bountyOf`, and the getters of the state above.

Events: `FeeTaken`, `CreditWithdrawn`, `PoolClaimed`, `PoolRolled`,
`Listed`, `Delisted`, `Purchased`, `OrderClosed`, `ChannelOpened`,
`ChannelToppedUp`, `ChannelSettled`, `ChannelClosed`, `ScoreChallenged`,
`BountyPosted`, `BountyClaimed`, `VaultOpened`, `BountyClosed` (outcome 1
won, 2 unmet, 3 lapsed, 4 void).

Reverts: `"not paired"`, `"zero address"`, `"bad cap"`, `"over cap"`,
`"listing exists"`, `"bad listing"`, `"stake too small"`, `"bad
statement"`, `"machine inactive"`, `"unknown listing"`, `"wrong price
model"`, `"not operator"`, `"price above"`, `"not buyer"`, `"wrong
state"`, `"too early"`, `"too late"`, `"bad expiry"`, `"payee mismatch"`,
`"unknown channel"`, `"bad voucher"`, `"bad windows"`, `"zero amount"`,
`"too many claims"`, `"already claimed"`, `"not poster"`, `"vault
mismatch"`, `"not jury"`, `"unknown dispute"`, `"unknown pool"`, `"epoch
not over"`, `"nothing to claim"`, `"pool has weight"`, `"nothing to
roll"`, `"nothing to withdraw"`, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| fee | 10% of each payment (`FEE_DIVISOR` 10) |
| split of the fee | team 30%, creators 20%, work the rest |
| `EPOCH` | 7 days |
| `DELIVERY_WINDOW` | 3 days |
| channel grace | 1 day |
| vouchers per `settle` | 64 |
| claims per bounty | 8 |
| reveal window after claim window | at least 1 day |

## NoxJury

Purpose: panels of five bonded machines, drawn by warmed bond, voting by
commit and reveal. The contract that opened a panel is told the final
verdict through its `onVerdict`.

State: panels (subject, round, state, draw block, windows, seat lock,
jurors, commits, votes, exclusions), the opener of each panel, decisions
of first panels, appeal links, `credit`, `held`, `totalCredit`.
Immutables: bond, settlement, up to four clients, token.

| Function | Caller | Effect |
|---|---|---|
| `open(kind, subject, exclude) -> bytes32` | settlement or a client | Opens a first panel, drawn 5 blocks later; at most 9 exclusions. |
| `draw(jid)` | anyone | After the draw block, seats five distinct jurors by weight from the hash of that block, in at most 64 tries, locking a seat lock from each; skips excluded, inactive and under-bonded machines. If the hash is older than 256 blocks the draw block moves 5 blocks ahead. Fewer than five seated fails the panel. |
| `commitVote(jid, m, commit)` | juror operator | Within 2 days of the draw, commits `keccak256(abi_encode(jid, m, vote, salt))`. |
| `revealVote(jid, m, vote, salt)` | juror operator | In the following 2 days, reveals the vote. |
| `resolve(jid)` | anyone | After the reveal window, or once all five revealed. Fewer than 3 reveals: seats are settled, and a first panel in its first round is drawn once more, while a redrawn or appeal panel fails. Otherwise each outcome bit set by at least 3 reveals is set; the decision of a first panel is appealable for 2 days, an appeal panel is final at once. |
| `appeal(jid) -> bytes32` | anyone | Within the appeal window, pulls 5 seat locks and opens an appeal panel excluding the first panel exclusions and jurors. |
| `finalize(jid)` | anyone | After an unappealed window, makes the decision final and reports it. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

When seats are settled, a juror keeps its seat by revealing a vote equal
to the outcome (or, with no decision, by revealing at all). The others
forfeit up to the seat lock from free bond through `forfeit`, shared by
the keepers' owners. An appeal that reverses the decision replaces it; one
that fails leaves the first decision final. Either refunds the deposit.
An appeal that upholds the decision pays the deposit to the appeal
the owners of the majority, the first taking the remainder. A failed first panel is
reported to its opener with `failed` set.

Views: `panelOf`, `decisionOf`, `clientOf`, `appealOf`, and the getters of
the state above.

Events: `JuryOpened`, `JuryDrawn`, `VoteCommitted`, `VoteRevealed`,
`Verdict`, `JuryFailed`, `Decided`, `Appealed`, `VerdictFinal`,
`SeatsForfeited`.

Reverts: `"not paired"`, `"not settlement"`, `"wrong state"`, `"unknown
jury"`, `"too early"`, `"too late"`, `"not operator"`, `"not juror"`,
`"already voted"`, `"bad reveal"`, `"zero address"`, `"nothing to
withdraw"`, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| panel size, majority | 5, 3 |
| draw delay | 5 blocks |
| draw tries | 64 |
| commit, reveal and appeal windows | 2 days each |
| appeal deposit | 5 seat locks |
| outcome bits | 8 |

## NoxReleaseRegistry

Purpose: release digests anchored on chain and attested by bonded machines
that rebuilt them. The bond asks it whether a release counts.

State: anchors (publisher, source hash, recipe digest, claimed digest,
time), claims keyed by `keccak256(abi_encode(anchorId, digest))` (state,
attesters, challenger, fee, stake, jury), attestations per anchor and
machine, the latest window end per claim, `held`, `credit`,
`totalCredit`. Immutables: bond, jury, treasury, `juryFee`, `stake`.
Claim states: unclaimed, open, challenged, refuted, upheld.

| Function | Caller | Effect |
|---|---|---|
| `publish(sourceHash, recipeDigest, digest) -> bytes32` | anyone | Anchors a source and recipe with the digest the caller claims. |
| `attest(anchorId, machineId, digest)` | machine operator | Records a rebuild to `digest`, once per machine and anchor, at most 9 attesters per claim, while the claim is open or upheld; locks one seat lock of bond for 7 days. |
| `releaseLock(anchorId, machineId)` | anyone | After the 7 days, unless the claim is challenged, unlocks the bond of the attester. |
| `challenge(anchorId, digest) -> bytes32` | anyone | For an open claim with attesters, pulls `juryFee + stake` and opens a jury excluding the attesters. |
| `onVerdict(juryId, outcome, failed, winners)` | jury | Applies the verdict, below. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

`reproduced(anchorId, digest)` is true when the claim is upheld, or open
with at least 3 attesters and the window of every attester passed. A verdict
that the digest reproduces upholds the claim; one that it does not refutes
it, and every attester with bond left is slashed for the challenger. A
failed jury reopens the claim. The table in `economics.md` gives where the
fee and stake go.

Views: `reproduced`, `claimOf`, and the getters of the state above.

Events: `Anchored`, `Attested`, `LockReleased`, `Challenged`, `Upheld`,
`Refuted`, `ChallengeFailed`, `AttesterSlashed`, `AttesterGone`,
`Credited`, `CreditWithdrawn`.

Reverts: `"not paired"`, `"zero address"`, `"zero digest"`, `"already
anchored"`, `"unknown anchor"`, `"not operator"`, `"already attested"`,
`"wrong claim state"`, `"too many attesters"`, `"not attested"`,
`"already released"`, `"still locked"`, `"no attesters"`, `"not jury"`,
`"unknown jury"`, `"nothing to withdraw"`, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| attestation window | 7 days |
| quorum | 3 attesters |
| attesters per claim | 9 |
| jury subject kind | 4 (the settlement uses 1 to 3) |

## NoxShieldPool

Purpose: private transfers of ETH and $NOX. One transfer is one 1,506-byte
record, one proof and one `settle`, sent from any account. The proof
verifier is not part of this set: the constructor takes its address and
the code hash it must have.

State: `count` (transfers settled), a ring of the last 8,192 note-tree
roots, `spent` nullifiers, `owed` credits per recipient and asset.
Immutables: `VERIFIER`, `TOKEN`. Constant: `EMPTY_ROOT`, the empty tree
Poseidon2 root (Goldilocks, width 8, height 32).

| Function | Caller | Effect |
|---|---|---|
| `settle(record, proof, payee)` (payable) | anyone | Decodes the 14 header fields of the record; requires the insert index to equal `count`, the membership root to be one of the last 8,192 roots, canonical field words, values below 2^61 units, value moving in or out but not both, the asset to be ETH or `TOKEN`, a depositor equal to the sender, `msg.value` equal to an ETH deposit, and both nullifiers unspent; builds the 66 public words; requires the verifier to accept; records the new root; takes a token deposit with `transferFrom`; pays the amount out with bounded gas (2,300 for ETH, 60,000 for the token), crediting the recipient if the payment fails; sends fee plus tip in ETH to `payee`. |
| `claim(to, asset)` | anyone | Pays `to` its whole credit in `asset`. |

Views: `count`, `root(i)`, `EMPTY_ROOT`, `spent`, `owed`, `VERIFIER`,
`TOKEN`.

Event: `Transfer(index, record)`, with the keccak256 of the record.

Reverts: `"verifier code"`, `"record shape"`, `"index range"`,
`"stale"`, `"root window"`, `"field word"`, `"value range"`, `"both
ways"`, `"asset"`, `"depositor"`, `"value"`, `"spent"`, `"proof"`,
`"deposit"`, `"nothing owed"`, `"transfer"`.

### Amounts in the shielded pool

The record carries every value (fee, tip, amount in, amount out) in units
of 10^9 base units, each checked below 2^61. The pool multiplies by 10^9
when it moves tokens or ETH, so it never rounds and never holds a
remainder. A deposit or payout is therefore always a whole number of
units; an amount that is not a multiple of 10^9 base units cannot be
expressed in a record. `tools/deploy_plan.py` refuses a token whose supply
is 2^61 * 10^9 base units or more, so one note can hold the whole supply,
and six values below 2^61 sum below the Goldilocks modulus
(`formal/Formal/Nox/Token.lean`, `note_holds_supply`;
`ShieldConserve.lean`, `six_lt`).
