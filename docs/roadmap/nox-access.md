# What NOX opens

This page is for anyone deciding whether to hold NOX, and for whoever audits
the contracts. It lists each thing NOX gives access to in the NØNOS
ecosystem, the contract that enforces it, and the test that runs it end to
end. No team, operator or relayer stands in any of these paths. Each
contract has no owner, pause or setter (`formal/Formal/Nox/Deploy.lean`),
and every payout is a credit its holder withdraws.

The tests run on the four contracts as deployed together, at addresses
fixed in advance, on a local test EVM. The run on a fork of Ethereum
mainnet, `test_fork_market.py`, runs only when `NOX_FORK_RPC` names an RPC
endpoint
([`nox/vyper/tests/test_fork_market.py:5`](../../nox/vyper/tests/test_fork_market.py#L5 "NOX_FORK_RPC"));
its status is row E-12 in `docs/release/0.9.4/privacy.md`.

| NOX opens | What it takes | Enforced by | End to end |
|---|---|---|---|
| Bonding a machine | one machine per TPM; a quote from an enrolled key over a release the registry accepts, with device DMA confined by the IOMMU; at least the minimum bond | `NoxMachineBond`, `NoxQuoteCheck` | `test_nox_deploy.py`, `test_bond.py` |
| Earnings from bonding | a share of every bond slashed for lying, spread over active bonds and withdrawn | `NoxMachineBond` (`bond_reward`, rounding proved in `Reward.lean`) | `test_nox_access.py::test_a_bonded_machine_earns_its_share_of_a_slash` |
| Selling applications, skill packs and model packs | a listing signed by the machine operator, stake locked from its bond | `NoxWorkSettlement` | `test_nox_access.py::test_a_paid_install_and_an_escrowed_purchase_pay_the_seller` |
| Paying for installs and packs | paid at once, or held in escrow until the buyer confirms; 10% fee, split 50% work, 20% creators, 30% team | `NoxWorkSettlement` | same test; the split is proved in `Fee.lean` |
| Pay-per-use | a channel the payer opens and settles with signed vouchers | `NoxWorkSettlement` | `test_channels.py` |
| Bounties | a reward and a sealed test vault; bonded machines claim; a jury re-runs the hidden tests | `NoxWorkSettlement`, `NoxJury` | `test_nox_access.py::test_a_bounty_is_judged_by_the_jury_and_paid_and_jurors_are_paid` |
| Jury duty and its pay | a warmed bond; seats drawn by bond weight; jurors with the majority share the fee | `NoxJury`, `NoxMachineBond` | same test |
| Release attestation | a bonded machine rebuilds a release and locks the bond of a seat behind its digest; three unchallenged attestations, or an upholding jury, accept it | `NoxReleaseRegistry` | `test_nox_deploy.py` |
| Proving another machine wrong | anyone holding two contradicting signed statements takes half the bond of the liar | `NoxMachineBond` | `test_bond.py`, `test_nox_access.py` |

## What it does not open

- **Funds on a STARK verifier answer.** The on-chain verifier of the
  attestation proofs checks the point of v4, at 78 provable bits with the
  round errors summed
  ([`nox/vyper/src/NoxV4Verifier.vy:33`](../../nox/vyper/src/NoxV4Verifier.vy#L33 "PROVABLE_BITS")).
  Its `RELEASES_FUNDS` is `PROVABLE_BITS >= FUNDS_THRESHOLD_BITS`, with the
  threshold at 100 bits, so it is false and no NOX contract moves funds on
  its answer
  ([`nox/vyper/src/NoxV4Verifier.vy:35`](../../nox/vyper/src/NoxV4Verifier.vy#L35 "RELEASES_FUNDS")).
  A verifier at 100 bits or more would release from its deployment (SC-7).
- **Anonymity.** Payments are public; a machine is named by its bond id
  (`docs/roadmap/nox-agora.md`).

## What it relies on

- The set holds $NOX (`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`) and
  deploys no token of its own. Until block 26,574,147 a 3-of-5 Safe held the
  transfer fee of the token, blacklist, pause and emergency stop, and could
  upgrade it (THREAT-MODEL-FUNDS X15). The final upgrade of the token, made at
  that block, removed every one of those powers except lowering the tax and
  ended every upgrade path; `nox/vyper/tools/deploy_plan.py` refuses mainnet
  $NOX unless the code behind its proxy matches that
  pinned code hash of the implementation and its upgrade path is closed.
  An earlier design moved holders to a new token by balance snapshot; it
  was retired so that holders keep one token and claim nothing.
- The genesis releases named at deployment are trusted for their first 180
  days.
- The share of a party of jury seats is its share of drawn bond, bounded by the
  yearly cap and by the TPMs it has enrolled.

The trust rows are E-1, E-6 and E-9 in `docs/release/0.9.4/privacy.md`.
