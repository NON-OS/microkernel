# Deploying the NOX set on mainnet

The steps that put the thirteen NOX contracts on Ethereum mainnet, in order,
with the command for each. The deployer sends them; every tool here only
reads the chain or writes files, and none reads a key. What each contract
is, its parameters and the evidence behind them are in the
[mainnet dossier](mainnet-dossier.md).

## Before the day

1. Every NOX row of [`docs/release/0.9.4/privacy.md`](../release/0.9.4/privacy.md)
   has passed, and row E-10 records the decision to deploy.
2. The owner decisions are taken and written into one configuration file,
   `CONFIG.json`, with the keys the dossier lists under "Inputs the
   deployment needs": the deployer and its next nonce, `token`, `team`,
   `enrol_roots`, `genesis_images` and the fee, bond and cap values. A
   configuration that names a treasury is refused.
3. The deployer is a fresh account: it sends nothing but these thirteen
   transactions, in order, so its nonces give the addresses.
4. The tree is the commit that passed the chain gate, built with the
   pinned compiler: `pip install --require-hashes -r nox/vyper/compiler.lock`
   (vyper 0.4.3).

## The plan

From `nox/vyper`, against a node that serves mainnet state:

```sh
python3 -I tools/verify_deployment.py plan CONFIG.json "$RPC_URL" > PLAN.json
python3 -I tools/mainnet_dossier.py CONFIG.json 1 > DOSSIER.txt
python3 -I tools/deploy_commands.py PLAN.json send/ > send/COMMANDS.sh
```

`plan` reads $NOX on the chain and refuses unless it runs its final
implementation with the upgrade path closed, then deploys the thirteen
contracts in a local fork only and checks every pairing and parameter.
`PLAN.json` holds, per nonce, the contract, its predicted address and the
initcode to send. `DOSSIER.txt` holds the hashes anyone can recompute from
the tree. `send/` holds one initcode file per transaction, `SHA3SUMS` with
the keccak-256 of each, and one `cast send --create` line per transaction,
in nonce order, each pinned to its nonce.

## Right before sending

```sh
python3 -I tools/verify_deployment.py before PLAN.json "$RPC_URL"
```

It refuses unless the deployer has sent exactly the nonces before the
plan, every planned address is empty and $NOX still passes its final
checks.

## Sending

Run the thirteen lines of `send/COMMANDS.sh` one at a time, in order, with
`SIGNER` replaced by the signer option of the deployer (a hardware wallet,
for example `--ledger`). After each, check that the receipt has status 1
and that `contractAddress` is the address on its line; any other address
stops the deployment. Keep each receipt: its block number is the block the
OS reads logs from.

## After sending

```sh
python3 -I tools/verify_deployment.py after PLAN.json "$RPC_URL" > AFTER.json
```

It refuses unless every planned address holds the planned runtime and its
immutables and every one of the 45 checks of `deploy_plan.self_check`
passes: each contract names the others it pairs with, every fee, stake,
cap and team address is the configured one, the jury serves only the
release registry, the proof bounty and the enrolment, the bond reads that
enrolment and names it no client, and the listing registry signs
under the OS domain. None of the thirteen has an owner, admin, pause, setter
or upgrade path (`nox/vyper/tools/check_no_privilege.py`), so there is nothing to
hand over or renounce. `AFTER.json` gives, per contract, the keccak-256 of
its deployed code.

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

NoxEnrolment has no slot yet: the software that asks a jury to admit a
machine key reads its address from `PLAN.json` until the registry carries one.

The build refuses a slot whose code is not pinned (`all_read`), and the
wallet and settlement refuse other code at runtime.

## Source verification

Once deployed, the source of each contract and its compiler settings
(vyper 0.4.3, `# pragma optimize codesize`, EVM version as in the source)
go to a public verifier. Anyone can check the result without it: compile
the tree with the pinned compiler and compare with `DOSSIER.txt`.

## Rehearsed

On a fork of mainnet at block 26,599,999, nothing sent, with the devnet
values and a fresh stand-in deployer: `plan` passed against the live
$NOX; `before` found the deployer at nonce 0 and the thirteen addresses
empty; the thirteen creations from `deploy_commands.py` order landed at
their planned addresses; `after` passed its 45 checks and returned the
thirteen pins. `nox/vyper/tools/fork_dry_run.py` at the same block passed, with the
sizes and creation gas the dossier records (33,162,070 gas for the
thirteen).

## Checklist

- [ ] Every NOX row of the 0.9.4 privacy page passed; E-10 decided.
- [ ] `CONFIG.json` holds the decided values; no treasury.
- [ ] Fresh deployer, funded for about 34 million gas.
- [ ] At least 25 founding machines under `enrol_roots`, so a jury can be drawn.
- [ ] `plan` passed; `PLAN.json`, `DOSSIER.txt` and `send/` kept with the commit.
- [ ] `before` passed within the hour before sending.
- [ ] Thirteen transactions sent in order; each receipt status 1 at its planned address.
- [ ] `after` passed; `AFTER.json` kept.
- [ ] `mainnet.rs` filled from `PLAN.json`, the receipts and `AFTER.json`; the OS builds.
- [ ] Sources verified publicly.
