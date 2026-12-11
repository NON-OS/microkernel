# What NOX unlocks

This page is for anyone deciding whether to hold NOX, and for whoever audits
the contracts. It lists each thing NOX gives access to in the NØNOS
ecosystem, the contract that enforces it, and the test that runs it end to
end. No team, operator or relayer stands in any of these paths. Each
contract has no owner, pause or setter (`formal/Formal/Nox/Deploy.lean`),
and every payout is a credit its holder withdraws.

The tests run on the four contracts as deployed together, at addresses
fixed in advance, on a local test EVM. A run on a fork of Ethereum mainnet
needs an RPC endpoint the test environment of this repository does not have; it
is open (row E-12 in `docs/release/0.9.4/privacy.md`).

| NOX unlocks | What it takes | Enforced by | End to end |
|---|---|---|---|
| Bonding a machine | one machine per TPM; a quote from an enrolled key over a release the registry accepts, with device DMA confined by the IOMMU; at least the minimum bond | `NoxMachineBond`, `NoxQuoteCheck` | `test_nox_deploy.py`, `test_bond.py` |
| Earnings from bonding | a share of every bond slashed for lying, spread over active bonds and withdrawn | `NoxMachineBond` (`bond_reward`, rounding proved in `Reward.lean`) | `test_nox_access.py::test_a_bonded_machine_earns_its_share_of_a_slash` |
| Selling applications, skill packs and model packs | a listing signed by the operator of the machine, stake locked from its bond | `NoxWorkSettlement` | `test_nox_access.py::test_a_paid_install_and_an_escrowed_purchase_pay_the_seller` |
| Paying for installs and packs | paid at once, or held in escrow until the buyer confirms; 10% fee, split 50% work, 20% creators, 30% team | `NoxWorkSettlement` | same test; the split is proved in `Fee.lean` |
| Pay-per-use | a channel the payer opens and settles with signed vouchers | `NoxWorkSettlement` | `test_channels.py` |
| Bounties | a reward and a sealed test vault; bonded machines claim; a jury re-runs the hidden tests | `NoxWorkSettlement`, `NoxJury` | `test_nox_access.py::test_a_bounty_is_judged_by_the_jury_and_paid_and_jurors_are_paid` |
| Jury duty and its pay | a warmed bond; seats drawn by bond weight; jurors with the majority share the fee | `NoxJury`, `NoxMachineBond` | same test |
| Release attestation | a bonded machine rebuilds a release and locks the bond of a seat behind its digest; three unchallenged attestations, or an upholding jury, accept it | `NoxReleaseRegistry` | `test_nox_deploy.py` |
| Proving another machine wrong | anyone holding two contradicting signed statements takes half the bond of the liar | `NoxMachineBond` | `test_bond.py`, `test_nox_access.py` |

## What it does not unlock

- **Funds on a STARK verifier answer.** The on-chain verifier of the
  attestation proofs checks the point of v4, at 80 provable bits. Its
  `RELEASES_FUNDS` follows from that and is false, so no NOX contract moves
  funds on its answer. A verifier at 100 bits or more would release from its
  deployment (SC-7).
- **Anonymity.** Payments are public; a machine is named by its bond id
  (`docs/roadmap/nox-agora.md`).

## What it relies on

- NOX is a plain fixed-supply ERC-20. The NOX token deployed today
  (`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`, `abi/NOX_WORK_V1.md`
  section 2) is not one: a 3-of-5 Safe holds its transfer fee, blacklist,
  pause and emergency stop, and can upgrade the token (THREAT-MODEL-FUNDS
  X15). So the set is built on NOX v2 (`nox/vyper/src/NoxToken.vy`), a
  plain ERC-20 with no admin. Its whole supply is the old token total
  supply at one snapshot block, and `NoxClaim.vy` pays each old holder its
  balance at that block once, by Merkle proof. A one-for-one exchange was
  not used: an upgrade able to mint old NOX or move others' balances would
  have drained v2 through it. Nothing done to the old token after the
  snapshot, a mint, an upgrade, a pause or a blacklist, reaches v2
  (`formal/Formal/Nox/Token.lean`). Whether to deploy v2 is the deployer
  decision.
- The genesis releases named at deployment are trusted for their first 180
  days.
- A party share of jury seats is its share of drawn bond, bounded by the
  yearly cap and by the TPMs it has enrolled.

The trust rows are E-1, E-6 and E-9 in `docs/release/0.9.4/privacy.md`.
