# NOX contracts: threat model

This page lists what the NOX contracts assume, which adversaries they
consider, and what each defence rests on. Where a defence rests on an
assumption rather than code, the page says so. The contracts are in
`nox/vyper/src`; `specification.md` describes their behaviour.

## Trust assumptions

These hold by design. A user relies on them, and they are stated here for
public release.

| Assumption | Why it is needed | What bounds it |
|---|---|---|
| NOX v2 is a plain fixed-supply ERC-20, claimed by balance snapshot | the old NOX token 3-of-5 Safe holds a fee, a blacklist, a pause and an emergency stop, and can upgrade it; a bond holding that token could be frozen or drained | v2 has no function beyond the three ERC-20 calls; nothing done to the old token after the snapshot block reaches v2 (`Token.lean`) |
| The snapshot root is the balances of the old token at the stated block | the holders of v2 are whoever the root names | anyone can recompute the root from chain data with `tools/snapshot_root.py`; it refuses balances that miss the total supply |
| The snapshot block is chosen after a public announcement | a block known in advance lets a holder arrange balances for it | a deployer decision, stated before deployment |
| The genesis releases are what their published PCR values say | the first machines need a release to bond on before any release is attested | at most four, named at deployment, accepted for 180 days only; after that only releases the registry reports reproduced count |
| The TPM enrolment roots name genuine TPMs | the bond counts machines by TPM | up to four roots, fixed at deployment; one TPM is one machine |
| The TPM signs only what the kernel measured | a quote is evidence of the kernel and capsules that ran | a TPM that can be made to sign arbitrary PCR values defeats attestation for that machine; its bond is what is at stake |
| Jury seats follow drawn bond | a jury of five decides disputes and challenges | seats are weighted by warmed bond, bounded by the cap and by the enrolled TPMs; bond added within 7 days of a draw buys no seat |
| The STARK verifier releases no funds below 100 provable bits | the v4 verifier gives 78, the round errors summed | `RELEASES_FUNDS` is derived from the constants and is False; no contract moves funds on its answer |

**Balances held by contracts.** the v2 of a contract is claimable only to that
the address of the contract. For an AMM pair, a burn or dead address, or a
contract that cannot call `claim` and move v2, that v2 stays locked
permanently. The same applies to the old token Safe, bridges and
exchange wallets, whose v2 reaches their users only if the contract
controllers act. How each class is treated is a deployer decision, stated
before deployment. `tools/snapshot_root.py` requires the deployer to name
every holder with code and lists each one with its balance, largest first.

**The old token upgrade powers.** The NOX v2 switch rests on the old
token Safe being able to upgrade it. This was confirmed at mainnet block
26,571,166 by `tools/check_old_token.sh`:

- The token (`noxVersion()` is `NONOS_NOX_MAINNET_V3_1`) is an ERC-1967
  UUPS proxy (OpenZeppelin 5.0.0) over implementation `0x9bf9…fb3c`.
- The Safe `0x3a52…7Ccc`, 3 of 5 owners, holds both `UPGRADER_ROLE` and
  `DEFAULT_ADMIN_ROLE`.
- On a local fork, `upgradeToAndCall` from any other address reverts with
  `AccessControlUnauthorizedAccount`, and from the Safe it succeeds.

So the Safe can replace the code of the token at any time. Anyone can rerun
the script at a later block.

**Supply bound.** `NoxToken` refuses a supply of `2^61 · 10^9` base units
or more (`MAX_SUPPLY`), and the snapshot tool refuses the same. A shielded
note, counted in units of 10^9 base units and range-checked below 2^61,
therefore holds the whole supply, and six such values sum below the field
modulus.

No relayer exists. Users and machines submit their own transactions, so a
direct submitter address and timing are public on chain, as for any
Ethereum transaction.

## Adversaries and defences

**A caller with no role.** It can call every external function. No
function lets any caller change a parameter, a pairing or another
the balance of address beyond the rules. The halmos check
`check_no_caller_changes_parameters` covers all selectors and arguments,
and the `Deploy.lean` tables are held to the ABI.

**A dishonest machine operator.** It can sign two conflicting statements
or contradict a release. Anyone proves either from the EIP-712 signatures,
and the whole bond is slashed. Running an unreproduced or altered release
is refused at registration. A quote must bind the release set, so a
capsule missing, extra or changed is another release.

**An operator with weak device isolation.** A machine whose IOMMU is
absent, not enforcing, or that leaves a device unconfined or in an
identity domain is refused. Here the contract decides by the definition of the kernel, which `NoxQuoteCheck` applies.

**A replayed or stale quote.** The challenge binds the chain id, the
the address of the bond, the machine, its operator and a reference block from the
last 256 blocks. A quote for another chain, bond or operator is refused.

**A Sybil buying jury seats.** Seats cost warmed bond, the cap bounds total
bond, and each machine needs its own enrolled TPM. A party holding most
warmed bond can still decide juries; the cap and the TPM count limit how
fast it gets there.

**A juror voting against the evidence.** Votes are committed, then
revealed. Minority jurors forfeit their seat locks, and an appeal re-runs
the case before five new seats.

**A false release challenge.** The challenger stakes, and pays the jury
fee. If the release reproduces, the stake goes to its attesters' owners.

**Reentrancy and token behaviour.** Every external call is behind
`@nonreentrant`. A token pull must arrive whole, so a fee-on-transfer
token is refused.

**Rounding.** Slash shares are set aside rounded up and harvested rounded
down. `Reward.lean` proves the bond never owes more than it set aside, and
a fuzzed run reproduces the overdraw the rounding of the reference allowed.
`BondLedger.lean` proves that over every run of register, top-up, exit,
withdrawal, harvest, slash and forfeit, the NOX balance of the bond is exactly
every bond plus every credit plus `reserved` plus `undistributed`, the sum
`solvent()` checks. `BondCover.lean` carries the rounding proof into those
calls: on every reachable state a reward claim, a slash and a forfeit go
through, a harvest never exceeding `reserved`.

**A forged STARK proof.** At 78 provable bits (78 summed: STARKs' calculator
sums the round errors of deployed format 7 to 78.0 to 78.3), forging is not ruled out at
the level funds require. That is why no funds depend on the verifier.

## Out of scope

The correctness of the kernel, the TPM vendors, the Ethereum client and
consensus, and front ends other than the NØNOS wallet. A machine operator
key is the operator to keep: a stolen key can sign statements that
slash its bond.
