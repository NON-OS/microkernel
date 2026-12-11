# Deploying the NOX contracts

Status: the script is BUILT and rehearsed on a local fork of mainnet. It
has never been run against any real network; the deployer runs it.

The five contracts are deployed by one script, `script/Deploy.s.sol`, from
five consecutive nonces of one sender, in the only order their immutables
allow:

| Nonce | Contract | Why here |
|---|---|---|
| n | NoxMachineBond | names the settlement (n+1), the jury (n+2) and its clients (n+3, n+4) by their future addresses |
| n+1 | NoxWorkSettlement | names the bond and the jury (n+2) |
| n+2 | NoxJury | checks it is paired with the bond and the settlement |
| n+3 | NoxReleaseRegistry | a client of the bond and the jury |
| n+4 | NoxProofBounty | a client of the bond and the jury |

Nothing about them can be upgraded: no proxy, no owner role, no `selfdestruct`
(GOVERNANCE.md). A mistake is fixed by deploying again, so the script
refuses before sending anything it can check.

## What the script refuses

Before it sends anything (`script/deploy/DeployChecks.sol`):

- a chain other than `NOX_CHAIN_ID`;
- a token that does not answer `noxVersion()` with `NONOS_NOX_MAINNET_V3_1`;
- a Safe, token or timelock address with no code;
- a timelock whose `getMinDelay()` is under 7 days;
- a timelock where the Safe is not a proposer, or neither the Safe nor
  everyone (`address(0)`) is an executor;
- a timelock where the sender still holds any role: admin, proposer,
  executor or canceller;
- a guardian that is the timelock or the sender, or a treasury that is the
  sender;
- a zero guardian, treasury, minimum bond, cap, jury fee or anchor stake;
- a fee above 1000 bps, or a `NOX_FEE_BPS` that does not fit 16 bits.

After the five exist (`script/deploy/DeployVerify.sol`), it refuses unless
every pairing holds (bond ↔ settlement ↔ jury, both clients on the bond and
the jury), each guarded contract names the configured timelock and guardian
and starts unpaused, and every parameter reads back as configured.

What it cannot check: a TimelockController does not list its role holders,
so the script can only test the addresses it knows. Deploy the timelock
with `admin = address(0)`, and read its `RoleGranted` events before step 3.

## Inputs

All are environment variables; none has a default.

| Variable | Meaning |
|---|---|
| `NOX_CHAIN_ID` | the chain the deployer means to deploy on |
| `NOX_TOKEN` | the NOX V3_1 token |
| `NOX_SAFE` | the 3/5 Safe that proposes and executes timelock calls |
| `NOX_TIMELOCK` | the TimelockController (step 1) |
| `NOX_GUARDIAN` | the guardian: pauses inflows, revokes a release |
| `NOX_TREASURY` | receives the treasury share of fees and slashes |
| `NOX_MIN_BOND`, `NOX_BOND_CAP` | the bond minimum and cap, in wei of NOX |
| `NOX_SETTLE_CAP` | the cap on NOX the settlement holds |
| `NOX_FEE_BPS` | the settlement fee, at most 1000 |
| `NOX_JURY_FEE` | the jury fee of the settlement and the proof bounty |
| `NOX_ANCHOR_STAKE` | the challenge stake of the release registry |

The guarded launch of GOVERNANCE.md sets the first caps small.

## Steps

1. Deploy an OpenZeppelin `TimelockController` with a minimum delay of
   604800 (7 days), the Safe as proposer and executor, and
   `admin = address(0)`. Read its `RoleGranted` events.
2. Simulate, which sends nothing:
   `forge script script/Deploy.s.sol --rpc-url <rpc> --sender <deployer>`.
   It prints the five addresses and fails on any refusal above.
3. Broadcast: the same command with `--broadcast` and the deployer
   signer. Foundry keeps the receipts under `broadcast/`.
4. The token Safe calls `setExemptions(addr, true, true)` for each of the
   five; every contract refuses a pull that arrives short until then.
5. Through the timelock: publish the first release, accept the enrolment
   root, then follow the guarded launch.

## On a network of the deployer choice

The script deploys on any EVM chain the deployer names with `NOX_CHAIN_ID`.
What that chain must have, and what happens when it does not:

- **The P256VERIFY precompile** (EIP-7951, address `0x100`). Without it a
  registration fails closed: every quote reads as a bad signature, and no
  machine can register (`test_attack_withoutThePrecompileEveryQuoteIsRefused`).
  The script does not check for it; register one machine on the new chain
  before raising any cap.
- **NOX V3_1 at `NOX_TOKEN`**, answering `noxVersion()` with
  `NONOS_NOX_MAINNET_V3_1`, or the script refuses. A chain without it needs
  NOX deployed or bridged there first, and the Safe of that token.
- **The Safe and a TimelockController** on that chain, set up as step 1.
- **Room for the deployment:** 16,539,203 gas for the five contracts; the
  settlement alone is 5,092,124, so a chain whose block gas limit is below
  that cannot take it in one transaction.
- **Blocks with a timestamp and a recent block hash**, as every Ethereum
  chain gives: the seed of the jury is a block hash fixed five blocks ahead, and
  every window is a timestamp (THREAT-MODEL X5).

The OS reads the contracts at the addresses its deployment table names
(`userland/nonos_nox_config/src/deploy/`); a new chain needs its own table
and chain id there before any image can use it.

## Rehearsal

`NOX_FORK_RPC=<mainnet archive rpc> tools/rehearse_deploy.sh` runs steps 1
to 3 on a local anvil fork kept at chain id 1, from an impersonated
throwaway address, with the live NOX and Safe. On commit 32e0db198 plus
this script, on x86_64 (Intel Xeon @ 2.10GHz) with forge 1.7.1, it
deployed the timelock and the five contracts, passed every check, and left
the sender at nonce 6. The same `deploy()` is tested both ways:
- on the fork, against the live NOX and Safe: `test_theOwnersDeploymentPairsAllFiveAndHoldsTheConfig`
  and one test per refusal (`test/fork/ForkDeploy.t.sol`);
- with no fork, so every `tools/check.sh` run holds them:
  `test_aFullRunPairsTheFive` and `test_refusals` (`test/deploy/DeployChecks.t.sol`);
- the after-checks against a real deployment, refusing each wrong value
  by name: `test_eachDifferentValueIsNamed` and
  `test_aPausedContractIsRefusedAtBirth` (`test/deploy/DeployVerify.t.sol`).

Deployment costs 16,539,203 gas for the five contracts (spec/GAS.md:
4,611,439 + 5,092,124 + 2,541,631 + 1,836,507 + 2,457,502).
