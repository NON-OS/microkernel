# Mainnet dossier of the NOX set

This page is the deployment of the Vyper set on Ethereum mainnet as it is
prepared, not as it is done. Nothing here deploys or sends a transaction:
every step below runs in a local EVM or reads public chain state. The set
is deployed only after every NOX row of
[`docs/release/0.9.4/privacy.md`](../release/0.9.4/privacy.md) has passed
and on an explicit decision taken at that time (row E-10).

## Parts

- [Parameters of the set, and the eligible machine minimum](mainnet-dossier-parameters.md)
- [What is open](mainnet-dossier-open.md)

## Inputs the deployment needs

`nox/vyper/tools/deploy_plan.py` builds the thirteen transactions from one
configuration ([plan](../../nox/vyper/tools/deploy_plan.py#L146 "plan"), which reads the keys below, for example [genesis_images](../../nox/vyper/tools/deploy_plan.py#L160 "genesis_images") and [tpm_jury_fee](../../nox/vyper/tools/deploy_plan.py#L192 "tpm_jury_fee")). Its mainnet values are not in the tree yet; each is a
decision.

| Key | What it is |
|---|---|
| `deployer`, `nonce` | the account that sends the thirteen transactions and its next nonce; every address follows from these two |
| `token` | $NOX, `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` |
| `team` | the receive-only address the settlement and escrow name for the team share (pending owner decision: keep, or redirect to creators, work pool or burn) |
| no `treasury` | owner decision: burn. The set burns what a treasury received (review T1, `burn` on $NOX); the settlement sends a jury fee with no winner and split remainders to the unspendable 0x...dEaD address (review T1b; the supply is not reduced, unlike the T1 burns); `deploy_plan.py` refuses a configuration that names a treasury ([deploy_plan.py](../../nox/vyper/tools/deploy_plan.py#L154 "treasury")) |
| `genesis_images` | the release images whose ids count for the first 180 days ([GENESIS_PERIOD](../../nox/vyper/src/bond_state.vy#L56 "GENESIS_PERIOD")) |
| `min_bond`, `bond_cap_start`, `bond_cap_ceiling` | the bond floor and cap schedule |
| `cap_start`, `cap_ceiling`, `jury_fee` | the settlement cap schedule and jury fee |
| `registry_jury_fee`, `registry_stake`, `bounty_jury_fee`, `tpm_jury_fee` | the registry, bounty and TPM challenge fees and the registry stake |
| `escrow_cap_start`, `escrow_cap_ceiling` | the escrow cap schedule |

The devnet values, the only complete configuration in the tree, are
`config()` in `nox/vyper/tools/devnet.py` ([`nox/vyper/tools/devnet.py:263`](../../nox/vyper/tools/devnet.py#L263 "config")).

## The dossier

`nox/vyper/tools/mainnet_dossier.py CONFIG.json [CHAIN_ID]` prints, for
each transaction in nonce order: the predicted address, the keccak-256 of
the initcode the deployer signs, the keccak-256 of the compiled runtime,
and the pin the OS carries for the address in `nonos_nox_config` (the
keccak-256 of the full deployed runtime, immutables included). It runs
`deploy_plan.plan()` and deploys the set in a local titanoboa EVM twice, a
week apart. A contract whose runtime differs between the two holds the
time of its deploy block and is reported `after deploy` ([mainnet_dossier.py](../../nox/vyper/tools/mainnet_dossier.py#L14 "week")).

The order is `ORDER` in `deploy_plan.py` ([ORDER](../../nox/vyper/tools/deploy_plan.py#L76 "ORDER")).

| Order | Contract | Pin known before the deploy |
|---|---|---|
| 0 | NoxV4Openings | yes |
| 1 | NoxV4Verifier | yes |
| 2 | NoxQuoteCheck | yes |
| 3 | NoxMachineBond | no: genesis time |
| 4 | NoxWorkSettlement | no: cap schedule starts at its deploy time |
| 5 | NoxJury | no: holds the genesis end of the bond, set at its deploy time |
| 6 | NoxReleaseRegistry | yes |
| 7 | NoxProofBounty | yes |
| 8 | NoxDepositForwarder | yes |
| 9 | NoxChunkEscrow | no: cap schedule starts at its deploy time |
| 10 | NoxListingRegistry | yes |
| 11 | NoxProofAnchor | yes |
| 12 | NoxTpmChallenge | yes |

`nox/vyper/tests/test_mainnet_dossier.py` runs the tool on the devnet
configuration and holds it to what the OS already carries: every address
is the one `userland/nonos_nox_config/src/deploy/devnet.rs` names, every
pin is the hash in `devnet_pins.rs`, and exactly these four contracts are
`after deploy` ([addresses and pins](../../nox/vyper/tests/test_mainnet_dossier.py#L37 "test_addresses_and_pins_are_the_ones_the_os_carries"), [the four](../../nox/vyper/tests/test_mainnet_dossier.py#L46 "test_only_the_deploy_time_contracts_wait_for_their_block")).

## The token the set holds

Every burn calls `burn` on the final $NOX, so a burn that reverted would
stop the flow it is in (verdicts, juror pay, slashing, `unlock`). Read on a
fork of mainnet at block 26,578,595, nothing sent: the proxy
`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` runs implementation
`0x961df76e76c4455fb7580a5e0330f03e4c07d409`, which matches the pinned
code hash (`final_ok`, [final_ok](../../nox/vyper/tools/deploy_plan.py#L241 "final_ok")); the EIP-1967 admin slot is zero;
`upgradeToAndCall` and `grantRole` revert even from the project Safe;
`paused()` is false and the code holds no pause, unpause or blacklist
selector; a transfer to address zero is refused and `burn` lowers the
balance and the total supply by the amount
(`nox/vyper/tests/test_fork_burn.py`, [test_fork_burn.py](../../nox/vyper/tests/test_fork_burn.py#L45 "test_the_final_nox_refuses_a_transfer_to_address_zero_and_burns")). The threat model records it.

## Steps, in order

Each step with its command and a checklist: [Deploying the NOX set on mainnet](mainnet-deploy.md).
1. Fix the configuration above and run the dossier on it. Keep its output
   with the commit it ran at.
2. Dry-run on a fork of mainnet at a recent block: `deploy_plan.plan()`
   with the configuration, against the forked chain, runs the three final
   checks of $NOX on chain (`final_ok`) and sends the thirteen transactions
   to the fork only. `nox/vyper/tools/devnet.py` does the same on the local
   dev chain.
3. Pin in the OS: a `MAINNET` slot for each contract in
   `userland/nonos_nox_config/src/deploy/mainnet.rs`, at its predicted
   address, with the dossier pin; the four `after deploy` contracts are
   pinned from `eth_getCode` once deployed, after checking that the code
   starts with the compiled runtime and that its immutables decode to the
   configured arguments and their deploy block time. The OS refuses any
   slot whose code is not pinned at build time (`all_read`, [deployment.rs](../../userland/nonos_nox_config/src/deploy/deployment.rs#L58 "all_read")), and the wallet and settle
   refuse other code at runtime.
4. Bytecode verification: anyone can recompute every hash above from the
   tree with the pinned compiler (`nox/vyper/compiler.lock`, vyper 0.4.3, [compiler.lock](../../nox/vyper/compiler.lock#L161 "vyper==0.4.3"))
   and the configuration; the source and compiler settings go to a public
   verifier only after the deployment.
5. Deploy: only on the decision of row E-10, from the configured deployer,
   in the planned nonce order. Any address that differs from the dossier
   stops the deployment.
