# 0.9.4 rows: privacy, decentralisation, NOX

Every privacy claim is a packet capture, a disk diff or a proof. Roadmap:
[privacy.md](../../roadmap/privacy.md),
[decentralisation.md](../../roadmap/decentralisation.md),
[nox-agora.md](../../roadmap/nox-agora.md).

## Privacy

| Row | Gate | Area | Status |
|---|---|---|---|
| PV1 | zero outbound packets without a yes over 24 hours idle, captured at the host | release | open |
| PV2 | every connection through Tor or Nym; no DNS outside the tunnel | release | open |
| PV3 | nothing identifying in anything that leaves, checked against captures | release | open: the published tree fails, 184 findings (docs/security/privacy-guarantees.md, section 4) |
| PV4 | everything at rest encrypted with keys held by the kernel, shown by a disk diff | release | open |
| PV5 | each application sees only its grants: files, network, devices, clipboard, screen, microphone, camera | release | open |
| PV6 | amnesic mode leaves nothing on disk, shown by a disk diff | release | open |
| PV7 | every claim published with its measurement | release | open |
| PV8 | no telemetry, analytics, crash upload or update check without a yes: capture over 24 hours of use | release | open |
| PV9 | every outgoing request listed in one page the user can read (O-N12) | desktop | open |
| PV10 | NØNOS is used with no account of any kind | release | open |

## Decentralisation

| Row | Gate | Area | Status |
|---|---|---|---|
| DC-1 | install, update, the Agora, publishing, backups and city visits need no server run by NØNOS or anyone else | release | open |
| DC-2 | updates and packages content-addressed and signed; any machine mirrors them | platform | open |
| DC-3 | fetched over Tor or Nym from any mirror or peer; the signature, not the source, is trusted: a tampered mirror is refused | platform | open |
| DC-4 | the Agora index on the NOX contracts, served peer to peer over Nym by bonded machines (W3) | platform | open |
| DC-5 | listings, receipts and packages verify offline | platform | open |
| DC-6 | city to city over Nym and onion services, no accounts (W3) | platform | open |
| DC-7 | the Mesh local-only (MS-5) | engine | open |
| DC-8 | the kill-switch gate: with every server NØNOS runs switched off, a fresh machine installs, updates, browses the Agora, installs an app, publishes one and visits another city; on two real machines | release | open |
| DC-9 | no key holder but the keys of the release signer (those of the trust anchor, the signing keys, and the enroll key the proofs' blinding is derived under); their ceremony and backup documented, never automated | release | open |

## NOX and the Agora

On a local mainnet fork only: no deployment, no transaction. Contracts with
no owner, administrator, pause or upgrade path, specified in Lean and
written in Vyper.

| Row | Gate | Area | Status |
|---|---|---|---|
| E-1 | machine bonds registered with a TPM quote (E2). Built: `nox/vyper/src/NoxMachineBond.vy`, with no owner, pause, release admin or setter. The P-256 quote must answer a block-bound challenge folded by BLAKE3 with the kernel posture, as `binding.rs` folds it. Equivocation and contradiction are provable by anyone, and the slash-share rounding is proved in `formal/Formal/Nox/Reward.lean`. Tested with real signed quotes, invariant fuzz over every state change, and deployment with the settlement, jury and registry (`test_nox_deploy.py`). Trust it carries:
- **The token:** the set runs on $NOX (`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`), whose final upgrade, made at block 26,574,147, removed the fee setter of the Safe, blacklist, pause, emergency stop and every upgrade path, leaving only the power to lower the tax. The deploy plan still refuses mainnet $NOX unless the code behind its proxy has the final implementation pinned code hash and its upgrade path is closed, read on chain. Payments into the set are untaxed (the token taxes only its listed Uniswap V2 pair) and must arrive whole.
- **Genesis:** up to four releases named at deployment count for 180 days without the registry. For that time, whoever deploys chooses which releases may bond.
- **Seats:** a jury seat is drawn in proportion to warmed bond, after a 7-day warm-up. So the share of a party of seats is its share of drawn bond, bounded by the yearly bonded cap and by the draw weight cap of six minimum bonds per machine. No list admits machines: one TPM is one machine only as far as TPM challenges and the daily audit find fakes, so the bound holds if a majority of bonded stake is genuine (`nox/vyper/docs/threat-model.md`). There is no other per-party cap.
Open: on a mainnet fork with a real TPM quote, and the symbolic run | desktop | open |
| E-2 | settlement: purchases, packs, pay-per-use, bounties, escrow (E3, E5) | desktop | open |
| E-3 | juries of five re-run hidden tests (E6). Contracts: verdict spec `formal/Formal/Nox/Jury.lean`; `nox/vyper` NoxJury, disputes and bounties; `test_jury.py`, `test_disputes.py`; `test_differential_jury.py`, 80 cases agreeing with the Solidity reference on the outcome of every party. Not compared: the jurors drawn (each seed binds the address of its jury, by design) and the fee split (out of scope, pinned by `Fee.lean`). OS side: `userland/nonos_nox_work` names the next juror step of a panel (`jury_step.rs`, held to the real NoxJury at 19 points by `test_jury_step.py`) and signs it under a jury duty the owner grants once (`jury_duty.rs`: one machine, NoxJury only, no value, gas and fee caps). The re-run of hidden tests that picks the vote, and the capsule that runs these on a booted image, are open | desktop | contracts built |
| E-4 | paid installs and creator payouts (E4) | desktop | open |
| E-5 | no privileged function in any contract; the fee split 50/20/30 exact (E10, E11). So far: `formal/Formal/Nox` (Fee, Ledger, Solvency, Privilege, Cap, BondPair); the settlement and jury in `nox/vyper` pass `check_no_privilege.py` and `check_reentrancy.py` with 0 findings; halmos shows the compiled split equals `Fee.lean` parts for every uint256 (`check_split_is_lean_parts`), so `work_bounds` holds of the bytecode. The direct halmos query of the work bound went unanswered (35 minutes of bitwuzla; longer runs cut short by session restarts). The bond and release registry are not yet in Vyper | desktop | open |
| E-6 | releases accepted only by reproduced builds (E12). Built: `nox/vyper/src/NoxReleaseRegistry.vy`, with no fee setter, pause or guardian. A release counts after three attesters' windows pass unchallenged, or when a jury upholds it, and is withdrawn only by a refuting jury, which slashes its attesters. It is fuzzed side by side with the reference registry. The genesis releases of the bond count for 180 days only, then only reproduced releases: for those 180 days the deployer choice of genesis releases is trusted, and anyone can recompute each genesis id as keccak256 of the image tag, the SHA-256 of the PCR selection and the PCR digest of a published, reproducible image. Open: end to end on the fork with a real rebuild | desktop | open |
| E-7 | anonymous STARK proofs verified on chain: bonded, running a published release, sealed tests passed, work done. Statement spec `formal/Formal/Nox/Anon.lean`. Soundness risk: [SC-7](security.md); the verifier releases no funds until SC-7 closes | desktop | open |
| E-7a | the anonymous membership statement: a private bonded leaf and a per-context tag (`formal/Formal/Nox/Anon.lean`), a new circuit in NON-OS/STARKs, since `nox_verify` v4 attestation leaf is public and its activity statement rests on shielded-pool nullifiers (`formal/Formal/Nox/V4.lean`). Not started; until it exists, NOX claims no anonymity in its documents or interface | desktop | open |
| E-8 | invariant fuzzing and symbolic checks on the compiled bytecode | desktop | in progress: halmos on the compiled bytecode in CI (`nox/vyper/tools/run_halmos.sh`, 19 checks: the fee split against `Fee.lean` and its three bounds, the cap, no caller changing parameters, slash and harvest accounting of the bond and the two-staker slash coverage, the bounty shares, the first anchor kept); stateful fuzzing nightly (`nox-vyper-deep.yml`, 7 suites, 5,000 sequences each). The three split bounds and `check_slash_two_covered` run under the integer solver of z3 (`nox/vyper/tools/halmos_solver.sh`), with two false claims that solver must not prove; each keeps its carrier, a CI check on the same bytecode and named Lean theorems. `check_slash_three_covered` has no solver pass and is carried by `check_slash_three_accounted` with `Reward.distribute`, `Reward.leave` and `Reward.pending_le_owed`; `nox/vyper/tests/test_carried_checks.py` holds all five. The fork suites passed on a local fork of mainnet at block 26,578,595 (`nox/vyper/docs/release-check.md`, 2026-12-11). The deep grid ran every suite at the nightly depth as 364 chunks of 100 sequences on seeds 101, 202, 303 and 404: 364 passed, 52,000 test cases; the market suite, the one that draws a jury, ran again on the proved seed, 52 of 52 (`nox/vyper/docs/fuzz-results.md`, log hashes in `nox/vyper/docs/fuzz-logs.sha256`). Nightly run of 2026-12-12: 24 of 28 jobs green; the four market slices lost their hosted runner after 35 to 90 minutes, twice, with no test failure in the log, while the same slice passed whole on a local machine (1,250 sequences, 66 min, 807 MB peak); the job now samples memory and disk and caps the test at 6 GiB. Open: a solver pass of `check_slash_three_covered`; a nightly with all 28 jobs green on record |
| E-9 | specification, threat model, economics and audit scope written (E9). To state among the trust assumptions, for public release: the set runs on $NOX in its final implementation (live since block 26,574,147), which ended every upgrade path and admin power but lowering the tax; the genesis releases are trusted for their first 180 days; jury seats follow drawn bond, bounded by the cap and by the draw weight cap, with fakes removed by TPM challenges and the daily audit; the STARK verifier releases no funds below 100 provable bits | desktop | written and reviewed: `nox/vyper/docs`, the trust assumptions in `threat-model.md`; the upgrade powers of the old token confirmed on a fork at block 26,571,166 (`nox/vyper/tools/check_old_token.sh`) |
| E-10 | mainnet only after two independent audits, a legal review and the decision of the deployer | release | open |
| E-11 | no relayer: users and machines submit their own transactions; what a direct submitter reveals documented | desktop | written and reviewed: `nox/vyper/docs/submitters.md`, shielded transfers by `docs/security/private-transfers.md` |
| E-12 | the marketplace of proofs: a listing bought, installed and paid on the fork, recorded | desktop | on chain: `nox/vyper/tests/test_fork_market.py` on a fork of block 26,571,166, the set deployed as planned (27 self-checks), v2 claimed at the real supply, a machine registered, a listing bought and the seller paid (P-256 on the test stand-in); the quote check on a real P256VERIFY by `test_anvil_quote.py` on anvil 1.8.6 with `--hardfork osaka`, a signed quote accepted and four altered ones refused, and on `--hardfork prague` (no precompile) the signed quote refused; the wallet install on the fork open |
| E-13 | NOX contracts autonomous: no owner or admin key, every parameter fixed or governed on chain, halmos and fuzz in CI, addresses and code hashes pinned in the OS. So far: on the set deploy_plan deploys, `nox/vyper/tests/test_autonomy.py` holds each runtime to its compiled code, finds no owner, admin, pause, upgrade, role, rescue or setter function in any ABI (the one own-record setter, setSealKey, is open to each machine operator) and none of their selectors in the deployed bytes, no DELEGATECALL, CALLCODE or SELFDESTRUCT in any runtime, and the deposit clone is EIP-1167 fixed to the forwarder; no parameter has a setter, so each is a constant or immutable. The OS pins the mainnet token by proxy, implementation and code hash, and the wallet review and settle refuse any other code (`userland/nonos_nox_config`, `pin_matches`); the devnet set is pinned by full runtime hash (`nox/vyper/tools/code_pins.py`). Open: mainnet addresses and hashes of the Vyper set, which is not deployed | release | open |
