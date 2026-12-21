# Mainnet dossier: what is open

What the dossier leaves open until the decision to deploy, and the fork dry run.

## Open

The dossier and its test make no network call. Every step that sends to
mainnet waits for the explicit decision of row E-10 taken at that time.

The fork dry run reads mainnet state and sends nothing:
`python3 -I nox/vyper/tools/fork_dry_run.py RPC_URL 26601144` ([fork_dry_run.py](../../nox/vyper/tools/fork_dry_run.py#L5 "deployment")) ran at block
26,601,144, reading through a local anvil fork of that block into a
local titanoboa EVM, with the stand-in configuration (devnet values, a fresh
deployer, no treasury): the final checks of $NOX passed against the live
token, the thirteen contracts landed at their planned addresses, and
`deploy_plan.self_check` passed. Each creation was measured as a
transaction of its own (review G1), under Prague rules; creation calls no
MODEXP, so Osaka prices it the same. Its output has sha256
`b042b0f70dd472fd90698e89efa40de422e425a284bc6f30a6242084d1a79441`.

| Order | Contract | Runtime bytes | Creation gas |
|---|---|---:|---:|
| 0 | NoxV4Openings | 10,644 | 2,347,388 |
| 1 | NoxV4Verifier | 19,834 | 4,327,588 |
| 2 | NoxQuoteCheck | 7,984 | 1,775,444 |
| 3 | NoxMachineBond | 23,592 | 5,164,922 |
| 4 | NoxWorkSettlement | 23,500 | 5,140,871 |
| 5 | NoxJury | 19,660 | 4,324,644 |
| 6 | NoxReleaseRegistry | 9,873 | 2,193,718 |
| 7 | NoxProofBounty | 14,578 | 3,217,666 |
| 8 | NoxDepositForwarder | 517 | 167,683 |
| 9 | NoxChunkEscrow | 13,738 | 3,033,105 |
| 10 | NoxListingRegistry | 2,443 | 581,682 |
| 11 | NoxProofAnchor | 587 | 180,520 |
| 12 | NoxTpmChallenge | 8,305 | 1,854,110 |

The thirteen creations take 34,309,341 gas in all; the run repeats with the mainnet
configuration. Each runtime is at most the EIP-170 limit of
24,576 bytes (NoxWorkSettlement is closest, 23,500 bytes, a margin of 1,076; NoxMachineBond
23,592, a margin of 984) and each creation is under the Osaka per-transaction gas cap of 2^24 =
16,777,216 (EIP-7825; the largest, NoxWorkSettlement, takes 5,140,871);
`nox/vyper/tests/test_mainnet_dossier.py` asserts both for every
contract and prints each margin ([test_every_contract_fits_eip_170_and_every_creation_the_osaka_cap](../../nox/vyper/tests/test_mainnet_dossier.py#L58 "test_every_contract_fits_eip_170_and_every_creation_the_osaka_cap")).

The storage of a deployment is fixed at its first deploy: the challenge
counters of reviews R2 and S1 add a mapping that moves later slots (in
the Solidity reference registry, `credit` moves from slot 10 to 11). That
holds for a fresh deployment only, which is the only kind the set has: no
contract upgrades.

- The mainnet configuration values.
- The fork dry run and the rehearsal (`mainnet-deploy.md`, "Rehearsed")
  with the mainnet configuration; both are done with the stand-in
  configuration.
- The four `after deploy` pins, read once deployed.
- The eligible machine minimum and the draw weight cap in the contracts
  (owner decision: fully autonomous, 25 by constant, [MIN_JURY_MACHINES](../../nox/vyper/src/NoxJury.vy#L60 "MIN_JURY_MACHINES"); unit J2).
