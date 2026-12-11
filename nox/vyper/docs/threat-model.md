# Security and threat model

This page lists what the contracts in `nox/vyper/src` assume, what each
party can and cannot do, and the known limits. Where a property rests on
an assumption rather than code, the page says so. Behaviour is specified
in `specification.md`; what a transaction makes public is in
`submitters.md`.

The Solidity contracts in `nox/package/contracts`, with their timelock
and guardian roles, are outside this model: they are a test reference for
the differential fuzz in `tests/` and are never deployed. No deploy path
in the repository names them (`nonos-ci/check-deploy-set.sh`); the only
deploy path is `tools/deploy_plan.py` and `tools/shield_plan.py`.

## Trust assumptions

| Assumption | Why the set needs it | What bounds it |
|---|---|---|
| $NOX runs its final implementation | the bond, settlement, jury, registry, proof bounty and chunk escrow hold $NOX | `tools/deploy_plan.py` refuses mainnet $NOX unless the code behind its proxy matches the pin in `tools/final_token_pin.json` (length and keccak256 with the two `__self` words masked, each `__self` equal to the implementation address), the EIP-1967 admin slot is zero, `upgradeToAndCall` from the Safe reverts, and `noxVersion()` is `"NONOS_NOX_FINAL"`. The final implementation has no upgrade, blacklist, pause or mint function; its Safe can only lower the buy and sell tax on the listed Uniswap V2 pair. |
| A transfer between an account and the set moves the exact amount | the ledgers count what they receive | $NOX taxes only transfers with its listed pair; `nox_flow.vy` reverts on any other balance change |
| The genesis releases are what their published PCR values and capsule sets say | the first machines need a release to bond on | at most four, named at deployment, counted for 180 days only; after that only releases the registry reports reproduced count |
| A machine runs in a genuine TPM | the per-machine draw cap counts one machine per TPM | no list admits machines: anyone may have a jury check any machine through `NoxTpmChallenge`, and once a day anyone may audit a machine the chain draws by weight, at no fee; each juror checking the endorsement chain against the pinned vendor roots and running TPM2_MakeCredential with the machine; one found not genuine, or silent through the two-day answer window, loses its bond, half to the challenger, and its endorsement key may register again under a fresh id, so a fake that took the key of a real TPM first does not shut that TPM out |
| A TPM signs only what the kernel measured | a quote is the evidence of the kernel, capsules and DMA posture | a TPM that signs arbitrary PCR values defeats attestation for that machine; its bond is what is at stake |
| A majority of seated jurors votes on the evidence | juries decide disputes, bounties and release challenges | seats are drawn by warmed bond, bounded by the cap; minority jurors forfeit their seat lock; an appeal re-runs the case before five other machines |
| The chain has P256VERIFY at `0x100` (EIP-7951) | the quote signature check | on a chain without it every quote is refused, so no machine registers (`tests/test_anvil_quote.py`) |
| A buyer keeps the refund address and salt its terms commit to | the chunk escrow pays a refund only to the committed address, and only a call that opens the commitment triggers it | a disputed order, or a funded one past its deadline, stays held until the opening is sent; nobody else can redirect it |
| The key of the payee opens only the order it was made for | a delivered key is public in `Delivered` and in `keyOf` | the cipher of each order is made under a fresh key (`userland/nonos_nox_chunks`); a key reused across orders opens all of them |

## Parties

| Party | Can | Cannot |
|---|---|---|
| any account | call every open function: register a machine with a valid quote, buy, open channels, post bounties, anchor and challenge releases, appeal, prove equivocation or contradiction for half the bond, settle shielded transfers, and run the timed steps (`warm`, `claimRewards`, `collect`, `close`, `lapseBounty`, `draw`, `resolve`, `finalize`, `releaseLock`, `roll_pool`, the escrow `release` and `fundFrom`, the proof bounty `judge`) | change a parameter or pairing; take the credit of another address; move funds outside the rules below |
| machine operator | send the registration of its machine (the operator key sends the transaction and pays the bond; the owner it names takes the rights), reattest, sign listing and claim statements, delist, attest releases, commit and reveal the votes of the machine; while the machine is active, publish rows in the listing registry under any publisher key and update or withdraw the rows bound to its machine | withdraw or move the bond; sign two statements for one slot without losing the whole bond; update or withdraw a registry row bound to another machine; publish again a withdrawn row; publish, update or withdraw while its machine is not active |
| machine owner | request exit, withdraw the bond 21 days later with nothing locked, receive slash shares and credit | withdraw while any bond is locked or before the delay |
| buyer | confirm an escrowed order, contest it within 3 days | take a held payment back outside a verdict |
| chunk escrow buyer | fund an order from its account or its deposit address, prove a chunk bad within 3 days of delivery, refund to its committed address a disputed order, an undelivered order after its deadline, or NOX left at the deposit address | take back an order whose key was delivered and whose chunks hash as listed; refund to any address but the committed one |
| chunk escrow payee | deliver the key up to the deadline, be credited the amount less the fee after the dispute window | be paid before the window ends or after a proven bad chunk; deliver after the deadline |
| proof bounty poster | seal the tests to a drawn panel before its commit end | recover the reward when its jury finds a passing claim; recover a sealed-tests reward by not sealing or by sealing garbage (both default to the revealed claimants) |
| proof bounty claimant (machine operator) | commit before the commit end, reveal its own commitment after it | claim with the revealed proof of another machine; claim twice; move the claim lock before the bounty closes |
| channel payer | sign cumulative vouchers | reclaim the deposit before one day after expiry |
| bounty poster | open the vault in the reveal window | recover the pot after letting the reveal window pass with claims |
| settlement, registry | lock, unlock, and slash a machine on a verdict they received; open juries | forfeit bond |
| proof bounty | lock and unlock claim locks; open juries | slash; take more than reward and fee from a bounty |
| any account, at the proof anchor | anchor any nonzero hash under kind 1 and any scope, first | change or remove an anchoring once made; anchor under another kind |
| deposit forwarder clone | approve the escrow for an amount the escrow names | move NOX by itself, or for anyone but the escrow |
| jury | lock, unlock, forfeit losing jurors' free bond up to a seat lock, report verdicts | slash |
| `team` address | receive 30% of every fee and jury fee remainders, and withdraw that credit | call anything with effect beyond its own credit (`Privilege.lean`, `team_no_power`) |
| burn | what a treasury received before review T1 (slash shares with no active bond, split remainders, the fee of a failed jury on an unsealed bounty) is burned with `burn` on the token | be received or withdrawn by any address (`test_autonomy.py`, `test_no_flow_credits_an_address_the_configuration_names`) |
| deployer | choose every parameter once, in the configuration `deploy_plan.py` reads | change any of them afterwards |
| $NOX Safe | lower the buy and sell tax on the listed pair | upgrade, pause, blacklist or mint |

`tools/check_no_privilege.py` refuses any source that compares
`msg.sender` with a contract-wide value, names a governance function or
variable, reads `tx.origin`, or reaches `selfdestruct`, a code-deploying
builtin, or a `raw_call` other than a static call or a gas-bounded payout
that cannot revert its caller. Role checks against the field of one object (the buyer of one order,
the operator of one machine) pass, since they grant nothing beyond that
object. Two narrow exceptions: `create_minimal_proxy_to` of an immutable
marked `# paired:`, with a salt and no value (the escrow deposit
addresses, whose code the constructor checks byte for byte), and an
external function whose name is a setter and nothing else, marked `#
own record:` and comparing `msg.sender` with one object role
(`setSealKey`, gated by the operator of the machine, a name the OS ABI
fixes). `Deploy.lean` proves that every gate is open or names contracts of
the set, and `tests/test_deploy_privilege.py` holds its tables to the
compiled ABI.

## Attacks and what stops them

| Attack | Defence |
|---|---|
| a replayed or stale quote | the challenge binds chain id, bond address, machine, operator and a block hash from the last 256 blocks |
| an unreproduced or altered release | refused at registration and reattestation; the release id covers the capsule set |
| weak device isolation | `NoxQuoteCheck` refuses a posture with no known IOMMU, one not enforcing, an unconfined grant or an identity-mapped device |
| a second form of a signature | s above n/2 and v other than 27 or 28 are refused in both EIP-712 domains |
| a voucher replayed or reordered | only the excess of the cumulative total over what is settled is paid |
| taking a pending registration under another owner | `register` accepts only the operator the quote binds as its sender (`tests/test_bond_register_sender.py`) |
| buying jury seats just before a draw | new bond weighs in the draw only after 7 days |
| one large bond, or a handful of machines, holding the draw | a draw weight counts at most 6 `minBond` and only while the machine could take a seat (active, warmed bond at least `minBond`, free bond at least the seat lock), so every counted weight lies in `[minBond, 6 minBond]` by construction; new jury work starts only while at least 25 machines had weight when the epoch began (`juryReady`, `"too few machines"`). Global bound: one machine holds at most 6 / (6 + 24) = 1/5 of the draw. Per panel: with 14 machines excluded of 25, one capped machine can hold up to 6 / (6 + 10) = 37.5% of the weight left to that panel, and seats are distinct, so one seat of five. Release liveness is checked at draw time, like exclusions, so a counted machine on a release that stopped counting is skipped there (`Formal/Nox/DrawCap.lean`, `tests/test_jury_minimum.py`, `tests/test_differential_cap.py`) |
| choosing the draw seed | the seed is the hash of a block fixed 5 blocks after the panel opens; past 256 blocks the draw block moves forward |
| moving seats once the seed is public (an exit, a warm, a forfeit, a lock elsewhere) | the draw reads the bond draw tree and each machine eligibility as they stood when the epoch of the draw block began, and runs in that epoch or moves its draw block; panels draw in the order they opened; a seat locks what is free and owes the rest, paid first from any bond that frees, and a lost seat takes the owed part too (`Formal/Nox/DrawEpoch.lean`, `tests/test_jury_epoch.py`, `tests/test_bond_seat.py`) |
| a false release challenge | the challenger loses the stake to the owners of the attesters |
| suspending a release by challenging it | a claim that counted before its challenge keeps counting until a refutation lands, and a failed jury burns the fee, so every challenge costs it (`tests/test_registry_challenge.py`) |
| making a release unchallengeable by failing its first jury | each challenge opens a jury of its own subject, so a claim whose jury failed can be challenged again (`tests/test_registry_rechallenge.py`) |
| making a score unchallengeable by failing its first jury | each score challenge opens a jury of its own subject, so a listing whose score jury failed can be challenged again, one jury at a time (`tests/test_score_rechallenge.py`) |
| reentrancy | every external function reaching a non-static external call is `@nonreentrant` (`tools/check_reentrancy.py`) |
| a $NOX burn that reverts and freezes verdicts, juror pay, slashing or unlock (review T1, R1) | every burn calls `burn` on the final $NOX, which cannot pause, block an address, run a hook on a transfer or a burn, upgrade or grant a role: its implementation is pinned by code hash (`tools/final_token_pin.json`, checked by `tools/deploy_plan.py` final_ok), `_authorizeUpgrade`, `grantRole` and `revokeRole` revert, the EIP-1967 admin slot is zero, and the code holds no pause, unpause or blacklist selector (read on a fork of mainnet at block 26,578,595: proxy `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`, implementation `0x961df76e76c4455fb7580a5e0330f03e4c07d409`, runtime keccak `0x0cb18d0d931a64a2ca90f2a3807178fe419d3fb1d5809a47b5f222a6c09717d6`; source `NOXTokenFinal.sol` in NON-OS/SmartContracts); a burn can only fail for lack of balance, which the ledger rules out |
| a token callback in the middle of the proof bounty verdict | the unsealed failed-jury fee is burned by an external call before the bounty closes; this holds because the token is the fixed $NOX with no callback and `onVerdict` is `@nonreentrant` |
| rounding that pays out more than set aside | shares set aside rounded up, harvests rounded down (`Reward.lean`); every token in the bond is a bond, credit, reserve or carry (`BondLedger.lean`, `bond_ledger`) |
| a payout recipient that reverts or burns gas in the shielded pool | payouts pass 2,300 gas for ETH (the recipient has that and the stipend of a call with value) and 60,000 for the token, and a failed payout becomes a credit; `claim` then pays it with 100,000 gas |
| a payee delivering a key whose chunks are not the listed ones | any chunk whose cipher leaf is under `cipherRoot` and whose decryption under the delivered key does not hash to its leaf under `chunkRoot` refunds the whole order |
| a buyer disputing a good chunk | the dispute reverts (`"chunk is good"`) unless both Merkle paths hold and the decryption differs from the listed hash; the payee is paid after the window |
| a dispute about the chunk of another order | both roots and the key are the order (its terms and its delivered key); a leaf binds its index and tree |
| a refund sent to the wrong address | it pays only `refundTo` opening the terms' `refundCommit`, whoever sends it |
| draining a deposit address | only the escrow can make a clone approve, and the escrow pulls only the amount of the order in `fundFrom` and only to the committed refund address of the order in `refund` |
| other code at a deposit address | the escrow takes only a forwarder whose runtime code hashes to `FORWARDER_CODEHASH` and names it, and the code of a clone is fixed by its initcode |
| claiming a proof seen in a reveal | a commitment binds the machine and precedes every reveal |
| a stranger rewriting or withdrawing the release row of a publisher | a row is bound to the machine of its first publish; only the operator of that machine, while the machine is active, updates or withdraws it (`tests/test_listing_registry.py`, `tests/test_listing_invariant.py`) |
| a later anchoring moving the block of an anchor | the first anchoring of a triple is kept; a later one changes nothing and logs nothing (`check_first_anchor_kept`, `tests/test_proof_anchor.py`) |

## Known limits

- The STARK verifier proves 78 bits, below the 100 required of anything
  that moves funds (`grep -n BITS src/NoxV4Verifier.vy`); `RELEASES_FUNDS`
  is False and no contract calls it.
- The jury seed is the hash of the draw block, and whoever builds that
  block, or buys it, can try hashes for free and seat its own machines
  (review J10, High, open): with one share in ten of the draw weight a
  party needs about 117 tries to hold three seats of five. Until the
  seed changes, a party that can build or buy the draw block of a
  panel decides it, and with three more machines its appeal; the
  honest majority below does not hold against it.
  `tests/test_jury_draw_grind.py`.
- A party holding most of the machines with draw weight decides juries.
  The per-machine draw cap (review J2) makes weight follow machines rather
  than bond; a party that splits its bond across machines with no genuine
  TPM gets around that cap until each is challenged and slashed, so the
  cap on total bond and the bond such a party risks bound how fast it gets
  there; the code cannot rule it out.
- `solvent()` holds for a plain fixed-supply token; a token whose balances
  moved without a transfer could break it, and then the bond takes no new
  bond.
- The registry root in the posture of a machine is recorded in an event and not
  checked on chain; it differs between machines on one release.
- The shielded pool takes token deposits with a plain `transferFrom` and
  does not measure the balance change; it relies on $NOX moving the exact
  amount between an account and a contract. Its proof verifier is not
  part of this set; the pool accepts the code hash given at construction.
- `NoxWorkSettlement` is 755 bytes under the EIP-170 limit, the proof
  bounty 10,724 and the chunk escrow 10,838 (`python3 -m pytest -q -s -p
  no:cacheprovider tests/test_size.py`).
- The chunk escrow does not slash the bond of the payee on a proven bad chunk:
  `Escrow.lean` leaves the slash to the bond, and nothing in the terms
  binds `bondId` to the payee who delivers, so a slash there would let a
  buyer name any machine. `bondId` is carried in the terms and the order
  id and checked by no call.
- A proven bad chunk moves the order to disputed; the whole amount is
  credited when the refund is sent with the opening of `refundCommit`,
  since the dispute call carries no refund address. Until then it stays
  held.
- The deposit addresses of the escrow use Vyper `create_minimal_proxy_to`
  initcode, whose 9-byte loader differs from the 10-byte one of
  `nonos_nox_chunks::clone_initcode_hash`; the deployed clone code is
  EIP-1167 either way. The hash the OS pins must be the escrow
  `FORWARDER_INITCODE_HASH()`, or NOX sent to the address it derives
  reaches no clone the escrow can deploy.
- Tokens other than NOX, and ETH, sent to a deposit address stay there.
- The pools of the escrow are weighted to the payee of each release, so a payee
  alone in an epoch claims back the 70% of the fee that goes to the pools.
- The proof bounty has no cap on what it holds.
- An operator key is the operator to keep: a stolen key can sign
  statements that slash the bond of its machine.
- The listing registry cannot check the publisher Ed25519 or ML-DSA-65
  release signature (the EVM has no precompile for either). Any active
  the operator of the machine can publish a row naming any publisher key, so the
  first publish of a `(listingId, releaseId)` pair can be taken by a
  machine that is not that of the publisher, which then blocks the publisher
  from that pair. Readers accept a row only when its `releaseHash` matches
  a document that publisher signed and its `bondId` is the machine that
  `NoxWorkSettlement.listingOf` records for the work listing the
  publisher-signed commerce block names (a Work mode sale names its work
  listing id, which commits to that machine). A commerce block in another
  settle mode names no machine, so for such an entry a row published first
  by another machine cannot be told apart and blocks the publisher from
  that pair.
- The registry takes `bondId` to be a `NoxMachineBond` machine id. On the
  work market the wallet sends the machine typed on its publish screen,
  once `machineOf` shows it active and operated by the sending account
  (`capsule_wallet_nonos/src/wallet/intent/machine.rs`). The wallet does
  not check that machine against the work listing of the commerce block;
  a row naming another machine is published and readers drop it under the
  rule above. A call that sends the `BOND_TAG` bond id of the Listing
  market (`marketplace_abi/src/ids/derive.rs`) is refused (`"not
  operator"`) unless that word happens to be a machine id whose operator
  sends it.
- A machine that is not active (exiting, exited or slashed, or whose
  release no longer counts) can neither update nor withdraw its rows; they
  stay published. Readers drop rows of an inactive bond themselves, with
  `NoxMachineBond.isActive`.
- `settle_proto/src/registry_current.rs` reads the Published and Withdrawn
  logs and does not filter by bond; it shows the latest publish of a pair
  that no Withdrawn names. Since the registry refuses a publish of a pair
  bound to another machine and any publish after a withdrawal, the logs
  never show a pair rewritten by a second machine or republished after
  its withdrawal.
- An anchor proves only that the hash existed by its block. Anyone may
  anchor any hash under any scope, including a listing id that is not
  theirs; `Anchored` names the sender.
- No relayer exists. Every call is sent by the account it concerns.

## Out of scope

The kernel, the TPM vendors and firmware, the Rust prover and verifier,
the Ethereum client and consensus, the wallet and front ends.
