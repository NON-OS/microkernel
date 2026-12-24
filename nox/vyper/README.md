# nox/vyper

The NØNOS contract set in Vyper: a machine bond that admits one machine
per TPM on a checked quote, a work settlement with a fixed 10% fee, a jury
of five bonded machines, a TPM challenge, a release registry, a proof bounty, an encrypted
package escrow with chunk disputes and its deposit forwarder, a listing
registry, a proof anchor, a TPM quote check, a STARK verifier in two contracts, and a shielded pool. The set holds the existing
$NOX token and deploys no token of its own. It is not deployed on any
network and has not been audited.

## $NOX

| Item | Value |
|---|---|
| Token (ERC-1967 proxy, Ethereum mainnet) | `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` |
| Implementation | `0x961df76e76c4455fb7580A5E0330F03e4C07d409`, since block 26,574,147 |
| Safe | `0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc` |

The implementation has no upgrade, blacklist, pause or mint function. The
Safe can only lower the tax of the token on its listed Uniswap V2 pair, which
is 0% on buys and 3% on sells (0 and 300 basis points, the first two words
of `cast call <token> "fees()(uint256,uint256,uint256,uint256,uint256,uint256,uint256)"
--rpc-url "$ETH_RPC_URL"`); transfers between wallets and contracts are
untaxed. `tools/final_token_pin.json` pins the implementation runtime
code and records its deployment and upgrade transactions and blocks
(`deployed.upgrade_block`). `tools/deploy_plan.py` refuses any other
implementation.

## Trust model

1. No contract has an owner, admin, pause, proxy, setter, `selfdestruct` or delegate call; every parameter is fixed at deployment. The one delegate call is in the deposit addresses of the chunk escrow: EIP-1167 clones of `NoxDepositForwarder`, whose code the escrow checks byte for byte at construction.
2. The set relies on $NOX for 18 decimals and a supply below 2^61 * 10^9 base units, checked by `tools/deploy_plan.py`, and for exact transfers, checked on each transfer by `src/nox_flow.vy`.
3. A machine is trusted as far as its TPM quote and its bond: a provable lie costs the whole bond, and a jury of five bonded machines decides what code cannot.

## Contracts

| Contract | Role | Runtime | Immutable data | Deployed size |
|---|---|---:|---:|---:|
| `NoxV4Openings` | Merkle openings and FRI folds of a v4 proof | 10,644 | 0 | 10,644 |
| `NoxV4Verifier` | the `nox_verify` v4 attestation verifier; moves no funds | 19,802 | 32 | 19,834 |
| `NoxQuoteCheck` | TPM quote, BLAKE3 binding, DMA posture, P-256 signature | 7,984 | 0 | 7,984 |
| `NoxMachineBond` | machine bonds, slashes, slash shares, jury draw weights | 23,016 | 576 | 23,592 |
| `NoxWorkSettlement` | listings, orders, channels, disputes, bounties, fee pools | 23,244 | 256 | 23,500 |
| `NoxJury` | panels of five, commit-reveal votes, appeals | 19,404 | 256 | 19,660 |
| `NoxReleaseRegistry` | release anchors, attestations, challenges | 9,713 | 160 | 9,873 |
| `NoxProofBounty` | proof and sealed-test bounties judged by the jury | 14,450 | 128 | 14,578 |
| `NoxChunkEscrow` | encrypted package orders, chunk disputes, refunds, fee pools | 13,514 | 224 | 13,738 |
| `NoxDepositForwarder` | the code of every order deposit address | 485 | 32 | 517 |
| `NoxListingRegistry` | release publication, updates and withdrawal by bonded machines | 2,411 | 32 | 2,443 |
| `NoxProofAnchor` | the block a hash was first anchored at | 587 | 0 | 587 |
| `NoxShieldPool` | private transfers of ETH and $NOX | 6,035 | 64 | 6,099 |
| `NoxTpmChallenge` | paid and daily TPM checks of a bonded machine by five drawn machines | 8,177 | 128 | 8,305 |

Sizes are in bytes, as compiled by the pinned Vyper 0.4.3 on 2026-12-24; the
EIP-170 limit is 24,576 bytes of deployed code, immutable data included.
Reproduce with the command below, which checks every contract but
`NoxTpmChallenge` against the limit:

```sh
python3 -m pytest -q -s -p no:cacheprovider tests/test_size.py
```

Each contract is assembled from the modules in `src/` named after it
(`bond_*.vy`, `settle_*.vy`, `jury_*.vy`, `registry_*.vy`, `proof_*.vy`,
`escrow_*.vy`, `v4_*.vy`, `shield_*.vy`, `tpm_*.vy`), with `nox_flow.vy`,
`fee_split.vy`, `eip712_sig.vy`, `channel_vouchers.vy` and `block_mix.vy` shared; the
chunk escrow also reuses `settle_ledger.vy` and `settle_pools.vy`.

## Build, test and verify

From `nox/vyper`:

```sh
pip install --require-hashes -r compiler.lock
pip install -r tests/requirements.txt
python3 -I tools/check_no_privilege.py src/*.vy
python3 -I tools/check_reentrancy.py src/*.vy
python3 -I tools/gen_bytecode.py --check
python3 -I tools/escrow_pins.py --check
tools/run_halmos.sh
tools/run_tests.sh pytest.log
```

The differential suites need the Solidity reference built first:

```sh
cd nox/package/contracts && python3 -I tools/fetch_deps.py && forge build --no-lint
```

The Lean specification builds from `formal/` with `lake build`, then
`formal/scripts/check_axioms.sh`. CI runs the checks above in
`.github/workflows/nox-vyper.yml`, and the Lean build in `.github/workflows/lean.yml`.

## Documents

| File | Topic |
|---|---|
| [docs/specification.md](docs/specification.md) | rules common to every contract, the deployment order, and an index of the topic pages that specify each contract: purpose, state, functions, events, reverts, constants |
| [docs/threat-model.md](docs/threat-model.md) | trust assumptions, what each party can and cannot do, known limits |
| [docs/submitters.md](docs/submitters.md) | what each call makes public |
| [docs/economics.md](docs/economics.md) | the fee and its split, pools, bonds, stakes, caps |
| [docs/gas.md](docs/gas.md) | the gas of every user call, the verifier and the shielded pool |
| [docs/operations.md](docs/operations.md) | deployment with `tools/deploy_plan.py` and `tools/shield_plan.py`, CI |
| [docs/release-check.md](docs/release-check.md) | the node-gated suites and their recorded runs |
| [docs/devnet-flows.md](docs/devnet-flows.md) | every flow of the set end to end on a local devnet, with a TPM, and the books checked after each |
| [docs/verification.md](docs/verification.md) | checkers, tests, fuzzing, halmos checks, Lean theorems |
| [docs/fuzz-results.md](docs/fuzz-results.md) | the stateful suites at the nightly deep depth, chunk by chunk |
| [docs/audit-scope.md](docs/audit-scope.md) | files, questions, materials and exclusions for an audit |
| [Internal contract reviews](docs/review/README.md) | findings and review scope by contract |
