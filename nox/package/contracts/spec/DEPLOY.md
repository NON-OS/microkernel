# Deploying the reference contracts

The reference is not deployed on any network. `script/Deploy.s.sol`
deploys the five contracts from five consecutive nonces of one sender, in
the only order their immutables allow:

| Nonce | Contract | Why here |
|---|---|---|
| n | NoxMachineBond | names the settlement (n+1), the jury (n+2) and its clients (n+3, n+4) by their predicted addresses |
| n+1 | NoxWorkSettlement | checks the bond names it and the jury |
| n+2 | NoxJury | checks it is paired with the bond and the settlement, and that each client is a client of the bond |
| n+3 | NoxReleaseRegistry | checks it is a client of the bond and the jury |
| n+4 | NoxProofBounty | checks it is a client of the bond and the jury |

## What the script refuses

Before sending anything (`script/deploy/DeployChecks.sol`):
- a chain other than `NOX_CHAIN_ID`;
- a token, Safe or timelock address with no code;
- a token whose `noxVersion()` is not the string `NONOS_NOX_MAINNET_V3_1`;
- a timelock whose `getMinDelay()` is under 7 days, where the Safe is not
  a proposer, where neither the Safe nor `address(0)` is an executor, or
  where the sender holds the admin, proposer, executor or canceller role;
- a zero guardian or treasury, a guardian equal to the timelock or the
  sender, or a treasury equal to the sender;
- a zero minimum bond, bond cap, settlement cap, jury fee or anchor stake;
- a fee above 1000 bps, or a `NOX_FEE_BPS` that does not fit 16 bits.

The $NOX token at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` answers
`noxVersion()` with `NONOS_NOX_FINAL` at its current implementation
(`cast call 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA "noxVersion()(string)" --rpc-url <mainnet rpc>`),
so the script as written refuses it with `NotNox`.

After deploying (`script/deploy/DeployVerify.sol`), it refuses unless
every pairing holds, each guarded contract names the configured timelock
and guardian and is unpaused, and every parameter reads back as
configured. A TimelockController does not enumerate its role holders, so
the script can test only the addresses it knows.

## Inputs

Environment variables, none with a default (`script/deploy/DeployConfig.sol`).

| Variable | Meaning |
|---|---|
| `NOX_CHAIN_ID` | the chain to deploy on |
| `NOX_TOKEN` | the token |
| `NOX_SAFE` | the Safe that proposes and executes timelock calls |
| `NOX_TIMELOCK` | the TimelockController |
| `NOX_GUARDIAN` | the guardian |
| `NOX_TREASURY` | receives the treasury share |
| `NOX_MIN_BOND`, `NOX_BOND_CAP` | the bond minimum and cap, in wei |
| `NOX_SETTLE_CAP` | the cap on the settlement `held` |
| `NOX_FEE_BPS` | the settlement fee, at most 1000 |
| `NOX_JURY_FEE` | the jury fee of the settlement and the proof bounty |
| `NOX_ANCHOR_STAKE` | the challenge stake of the release registry |

## Commands

- Simulate, sending nothing:
  `forge script script/Deploy.s.sol --rpc-url <rpc> --sender <deployer>`.
  It prints the five addresses or the refusal.
- Broadcast: the same with `--broadcast` and the signer of the deployer.
- Rehearse on a local fork: `NOX_FORK_RPC=<mainnet archive rpc>
  tools/rehearse_deploy.sh` forks mainnet at block 26550773 as chain 1,
  deploys a 7-day TimelockController driven by the token Safe, then runs
  the script with `--broadcast` from an impersonated address, against the
  token implementation in place at that block.

The script ends by printing that the token Safe must call
`setExemptions(addr, true, true)` for each contract. The current token
implementation has no such function
(`cast selectors $(cast code 0x961df76e76c4455fb7580A5E0330F03e4C07d409)`).

The same `deploy()` is tested with no fork in `test/deploy/DeployChecks.t.sol`
(`test_aFullRunPairsTheFive`, `test_refusals`) and
`test/deploy/DeployVerify.t.sol` (`test_eachDifferentValueIsNamed`,
`test_aPausedContractIsRefusedAtBirth`), and on the fork in
`test/fork/ForkDeploy.t.sol`
(`test_theOwnersDeploymentPairsAllFiveAndHoldsTheConfig` and one test per
refusal).

## What a chain must have

- The P256VERIFY precompile at `0x100`. Without it every registration
  fails (`test_attack_withoutThePrecompileEveryQuoteIsRefused`); the script
  does not check for it.
- Block hashes and timestamps: the jury seed is a block hash fixed five
  blocks ahead, and every window is a timestamp.
- Room for the deployment: 16,539,203 gas for the five contracts (GAS.md:
  4,611,439 + 5,092,124 + 2,541,631 + 1,836,507 + 2,457,502), the
  settlement alone 5,092,124. `tools/doc_numbers.py` fails if these differ
  from [GAS.md](GAS.md).

## Devnet

`NOX_FORK_RPC=<mainnet archive rpc> tools/devnet.sh` runs an anvil fork
of mainnet at block 26550773 as chain 31337 on 127.0.0.1:8545 and deploys
the five contracts with `script/DeployDevnet.s.sol`, which refuses any
other chain and uses its sender as timelock, guardian and treasury.
`tools/paid_install.sh` and `tools/work_reads.sh` then run a paid install
and record the answers of the chain for the tests of the OS.
