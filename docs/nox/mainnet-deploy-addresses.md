# Deploying the NOX set: the addresses NONOS reads

Which deployed addresses NONOS reads after the deployment, and how the sources are verified.

## The addresses NONOS reads

`userland/nonos_nox_config/src/deploy/mainnet.rs` is the one registry the
OS, the wallet, the market and Agora read. Each slot that is `None` today
becomes `at(ADDRESS, BLOCK, Runtime(HASH))`, as
`userland/nonos_nox_config/src/deploy/devnet.rs` does for the dev chain:
the address from `PLAN.json`, the block from its receipt, the hash from
`AFTER.json`.

| Slot | Contract |
|---|---|
| `publisher_bond` | NoxMachineBond |
| `settlement` | NoxWorkSettlement |
| `jury` | NoxJury |
| `release_registry` | NoxReleaseRegistry |
| `proof_bounty` | NoxProofBounty |
| `escrow` | NoxChunkEscrow |
| `listing_registry` | NoxListingRegistry |
| `proof_anchor` | NoxProofAnchor |
| `tpm_challenge` | NoxTpmChallenge |

The build refuses a slot whose code is not pinned (`all_read`), and the
wallet and settlement refuse other code at runtime.

## Source verification

Once deployed, the source of each contract and its compiler settings
(vyper 0.4.3, `# pragma optimize codesize`, EVM version as in the source)
go to a public verifier. Anyone can check the result without it: compile
the tree with the pinned compiler and compare with `DOSSIER.txt`.
