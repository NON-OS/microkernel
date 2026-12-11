# Security and threat model

This page lists what the contracts in `nox/vyper/src` assume, what each
party can and cannot do, and the known limits. Where a property rests on
an assumption rather than code, the page says so. Behaviour is specified
in `specification.md`; what a transaction makes public is in
`submitters.md`.

## Trust assumptions

| Assumption | Why the set needs it | What bounds it |
|---|---|---|
| $NOX runs its final implementation | the bond, settlement, jury and registry hold $NOX | `tools/deploy_plan.py` refuses mainnet $NOX unless the code behind its proxy matches the pin in `tools/final_token_pin.json` (length and keccak256 with the two `__self` words masked, each `__self` equal to the implementation address), the EIP-1967 admin slot is zero, `upgradeToAndCall` from the Safe reverts, and `noxVersion()` is `"NONOS_NOX_FINAL"`. The final implementation has no upgrade, blacklist, pause or mint function; its Safe can only lower the buy and sell tax on the listed Uniswap V2 pair. |
| A transfer between an account and the set moves the exact amount | the ledgers count what they receive | $NOX taxes only transfers with its listed pair; `nox_flow.vy` reverts on any other balance change |
| The genesis releases are what their published PCR values and capsule sets say | the first machines need a release to bond on | at most four, named at deployment, counted for 180 days only; after that only releases the registry reports reproduced count |
| The TPM enrolment roots name genuine TPMs | the bond counts one machine per TPM | at most four roots, fixed at deployment |
| A TPM signs only what the kernel measured | a quote is the evidence of the kernel, capsules and DMA posture | a TPM that signs arbitrary PCR values defeats attestation for that machine; its bond is what is at stake |
| A majority of seated jurors votes on the evidence | juries decide disputes, bounties and release challenges | seats are drawn by warmed bond, bounded by the cap and the enrolled TPMs; minority jurors forfeit their seat lock; an appeal re-runs the case before five other machines |
| The chain has P256VERIFY at `0x100` (EIP-7951) | the quote signature check | on a chain without it every quote is refused, so no machine registers (`tests/test_anvil_quote.py`) |

## Parties

| Party | Can | Cannot |
|---|---|---|
| any account | call every open function: register a machine with a valid quote, buy, open channels, post bounties, anchor and challenge releases, appeal, prove equivocation or contradiction for half the bond, settle shielded transfers, and run the timed steps (`warm`, `claimRewards`, `collect`, `close`, `lapseBounty`, `draw`, `resolve`, `finalize`, `releaseLock`, `roll_pool`) | change a parameter or pairing; take the credit of another address; move funds outside the rules below |
| machine operator | reattest, sign listing and claim statements, delist, attest releases, commit and reveal the machine votes | withdraw or move the bond; sign two statements for one slot without losing the whole bond |
| machine owner | request exit, withdraw the bond 21 days later with nothing locked, receive slash shares and credit | withdraw while any bond is locked or before the delay |
| buyer | confirm an escrowed order, contest it within 3 days | take a held payment back outside a verdict |
| channel payer | sign cumulative vouchers | reclaim the deposit before one day after expiry |
| bounty poster | open the vault in the reveal window | recover the pot after letting the reveal window pass with claims |
| settlement, registry | lock, unlock, and slash a machine on a verdict they received; open juries | forfeit bond |
| jury | lock, unlock, forfeit losing jurors' free bond up to a seat lock, report verdicts | slash |
| `team` address | receive 30% of every fee and jury fee remainders, and withdraw that credit | call anything with effect beyond its own credit (`Privilege.lean`, `team_no_power`) |
| treasury | receive slash shares when no bond is active, and registry remainders | anything beyond its own credit |
| deployer | choose every parameter once, in the configuration `deploy_plan.py` reads | change any of them afterwards |
| $NOX Safe | lower the buy and sell tax on the listed pair | upgrade, pause, blacklist or mint |

`tools/check_no_privilege.py` refuses any source that compares
`msg.sender` with a contract-wide value, names a governance function or
variable, reads `tx.origin`, or reaches `selfdestruct`, a code-deploying
builtin, or a `raw_call` other than a static call or a gas-bounded payout
that cannot revert its caller. Role checks against the field of one object (the buyer of one order,
the operator of one machine) pass, since they grant nothing beyond that
object. `Deploy.lean` proves that every gate is open or names contracts of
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
| buying jury seats just before a draw | new bond weighs in the draw only after 7 days |
| choosing the draw seed | the seed is the hash of a block fixed 5 blocks after the panel opens; past 256 blocks the draw block moves forward |
| a false release challenge | the challenger loses the stake to the attesters' owners |
| reentrancy | every external function reaching a non-static external call is `@nonreentrant` (`tools/check_reentrancy.py`) |
| rounding that pays out more than set aside | shares set aside rounded up, harvests rounded down (`Reward.lean`); every token in the bond is a bond, credit, reserve or carry (`BondLedger.lean`, `bond_ledger`) |
| a payout recipient that reverts or burns gas in the shielded pool | payouts forward 2,300 gas for ETH and 60,000 for the token, and a failed payout becomes a credit |

## Known limits

- The STARK verifier proves 78 bits, below the 100 required of anything
  that moves funds (`grep -n BITS src/NoxV4Verifier.vy`); `RELEASES_FUNDS`
  is False and no contract calls it.
- The proposer of the draw block can withhold it to bias the jury seed,
  at the cost of the block reward.
- A party holding most warmed bond decides juries. The cap and the
  number of enrolled TPMs bound how fast it gets there; the code cannot
  rule it out.
- `solvent()` holds for a plain fixed-supply token; a token whose balances
  moved without a transfer could break it, and then the bond takes no new
  bond.
- The registry root in the posture of a machine is recorded in an event and not
  checked on chain; it differs between machines on one release.
- The shielded pool takes token deposits with a plain `transferFrom` and
  does not measure the balance change; it relies on $NOX moving the exact
  amount between an account and a contract. Its proof verifier is not
  part of this set; the pool accepts the code hash given at construction.
- `NoxWorkSettlement` is 1,101 bytes under the EIP-170 limit
  (`python3 -m pytest -q -s -p no:cacheprovider tests/test_size.py`).
- An operator key is the operator to keep: a stolen key can sign
  statements that slash the bond of its machine.
- No relayer exists. Every call is sent by the account it concerns.

## Out of scope

The kernel, the TPM vendors and firmware, the Rust prover and verifier,
the Ethereum client and consensus, the wallet and front ends.
