# The NOX build package

Everything the deployer needs to build, test and deploy the NOX contracts on
their own network, with nothing left to guess. Nothing in this package has
been deployed to any network, and no transaction has been sent. Every
contract is built and tested here on a local fork of Ethereum mainnet with
the live NOX V3_1 token bytecode; the deployer runs the deploy scripts.

| Part | Where | State |
|---|---|---|
| NoxMachineBond | `contracts/src/NoxMachineBond.sol`, `contracts/spec/SPEC.md` | EXISTS, tested |
| NoxWorkSettlement: escrow, bounties, hidden test vaults | `contracts/src/NoxWorkSettlement.sol` | EXISTS, tested |
| NoxJury | `contracts/src/NoxJury.sol`, `contracts/spec/JURY-EVIDENCE.md` | EXISTS, tested |
| Fee router: cap 10%, timelocked, 70% verifiers, 20% creators, 10% treasury | inside NoxWorkSettlement (`settlement/SettlePools.sol`, `lib/FeeSplit.sol`) | EXISTS, tested |
| NoxProofBounty | `contracts/src/NoxProofBounty.sol`, `contracts/spec/PROOF-BOUNTY.md` | EXISTS, tested |
| NoxReleaseRegistry | `contracts/src/NoxReleaseRegistry.sol`, `contracts/spec/RELEASE-REGISTRY.md`, `abi/NOX_WORK_V1_2.md` | EXISTS, tested |
| ABI JSON | `abi/`, written by `contracts/tools/export.py` | EXISTS, drift-checked |
| Storage layouts | `layout/`, written by `contracts/tools/export.py` | EXISTS, drift-checked |
| Invariants, each with its test | `contracts/spec/INVARIANTS.md` | EXISTS |
| Threat model, attacker first, a test per attack | `contracts/spec/THREAT-MODEL.md`, `contracts/test/attack/` | EXISTS; hidden tests sealed to the drawn jurors BUILT (NoxProofBounty sealed mode) |
| Gas of every call, code size margins | `contracts/spec/GAS.md`, written by `contracts/tools/gas_table.py` | EXISTS, measured |
| Economics: why NOX, where it is held, team revenue, capture cost | `contracts/spec/ECONOMICS.md`, `contracts/tools/capture_sim.py` | EXISTS; simulation inputs labelled |
| Governance, pause and upgrade policy | `contracts/spec/GOVERNANCE.md` | EXISTS |
| Deploy script the deployer runs, with its refusals | `contracts/script/Deploy.s.sol`, `contracts/spec/DEPLOY.md`, `contracts/tools/rehearse_deploy.sh` | EXISTS, rehearsed on a local mainnet fork; never run on a network |

`contracts/tools/check.sh` runs the whole check: dependency pins, format,
build with warnings denied, the ABI and layout drift check, then four
static checks (every test the spec pages cite exists; NOX leaves only
through `withdrawCredit` or `claimPool`; DEPLOY quotes GAS current
deployment gas; ECONOMICS' capture table is that of the simulation), the unit,
fuzz and invariant suites, halmos, and, with `NOX_FORK_RPC` set, the fork
suite.
