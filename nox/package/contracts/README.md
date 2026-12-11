# NØNOS work contracts: Solidity reference

These Solidity contracts are a test reference for the differential fuzz
against the Vyper set, and they are never deployed. They implement the
NØNOS work contracts: how NØNOS machines pay each other for what they
build and check, and how a machine puts NOX behind what it signs.

The only deployable set is the Vyper set in `nox/vyper`, deployed by
`nox/vyper/tools/deploy_plan.py`. That set has no owner, admin, timelock
or guardian. The differential tests in `nox/vyper/tests`
(`test_differential.py`, `test_differential_bounty.py`,
`test_differential_jury.py`, `test_registry.py`, `test_bond_tpm.py`, with
`reference.py` and `bounty_kit.py`) load the forge artifacts built here
into an in-process EVM and compare behaviour call by call. The two sets
differ by design where `nox/vyper/README.md` says so, for example in the
fee split and in the timelock and guardian roles this reference keeps.

There is no deploy script here. The reference contracts take $NOX, the
existing ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`, as a
constructor immutable; the tests construct them against mock tokens.

## Contracts

| Contract | Role | Specification |
|---|---|---|
| NoxMachineBond | TPM-attested registration, bonds, locks, slashes, the jury draw tree | [SPEC.md](spec/SPEC.md), [TPM-QUOTE.md](spec/TPM-QUOTE.md) |
| NoxWorkSettlement | listings, paid and escrowed purchases, pay-per-use channels, bounties, fee pools | [SPEC.md](spec/SPEC.md) |
| NoxJury | five-juror panels, commit-reveal votes, appeals | [SPEC.md](spec/SPEC.md), [JURY-EVIDENCE.md](spec/JURY-EVIDENCE.md) |
| NoxReleaseRegistry | release digests and attested rebuilds | [RELEASE-REGISTRY.md](spec/RELEASE-REGISTRY.md) |
| NoxProofBounty | rewards for proofs and sealed-test solutions | [PROOF-BOUNTY.md](spec/PROOF-BOUNTY.md) |

## Specification index

| Page | Content |
|---|---|
| [SPEC.md](spec/SPEC.md) | parameters; every operation of the bond, the settlement and the jury |
| [TPM-QUOTE.md](spec/TPM-QUOTE.md) | the registration quote, its parser and signature check; releases |
| [RELEASE-REGISTRY.md](spec/RELEASE-REGISTRY.md) | NoxReleaseRegistry |
| [PROOF-BOUNTY.md](spec/PROOF-BOUNTY.md) | NoxProofBounty, including sealed tests |
| [JURY-EVIDENCE.md](spec/JURY-EVIDENCE.md) | what each vote bit asserts; off-chain formats jurors read |
| [INVARIANTS.md](spec/INVARIANTS.md) | invariants I1 to I21, P1 to P25, R1 to R17, the tests that hold them, and the commands |
| [THREAT-MODEL.md](spec/THREAT-MODEL.md) | attackers, attacks X1 to X15, their tests and what is left |
| [ECONOMICS.md](spec/ECONOMICS.md) | where NOX is held, the fee, the share of the treasury, capture odds |
| [GAS.md](spec/GAS.md) | gas of every external function and code sizes, generated |
| [GOVERNANCE.md](spec/GOVERNANCE.md) | the powers of the timelock and guardian roles in this reference |
| [INSTALL-GATE.md](spec/INSTALL-GATE.md) | how the OS installs an entry sold through a listing |
| [LEGAL-QUESTIONS.md](spec/LEGAL-QUESTIONS.md) | legal questions the code raises, and the facts they depend on |

The interface (ids, Statements, Vouchers, events) is in
`abi/NOX_WORK_V1.md` and `abi/NOX_WORK_V1_2.md` at the repository root.
The generated ABI and storage layout of each contract are in
`nox/package/abi/` and `nox/package/layout/`.

## Layout

- `src/`: the five contracts, each composed from modules in `bond/`,
  `settlement/`, `jury/`, `registry/` and `proof/`; `common/Guarded.sol`
  (timelock and guardian); `lib/` (ids and tags, the TPMS_ATTEST parser,
  the P-256 precompile call, one-chunk BLAKE3, the Fenwick draw tree,
  Statements, Vouchers, the fee split, even splits, token pulls and sends);
  `interfaces/`.
- `test/lib`, `test/unit`: unit and fuzz tests against `MockNox`, a token
  that refuses zero transfers.
- `test/attack`: one or more tests per attack in THREAT-MODEL.
- `test/invariant`: stateful fuzzing through handlers.
- `test/symbolic`: halmos properties.
- `test/helpers`: quote builder, mock tokens, fixtures, signers, a jury
  driver.
- `tools/`: the checks below, `gas_table.py` (writes GAS.md) and
  `capture_sim.py`.

## Lint

`forge build --deny warnings` fails on any lint warning except these kinds,
left out by design in `foundry.toml`, each covered by a guard:

| Kind | Guard |
|---|---|
| reentrancy-events, reentrancy-no-eth | every external call goes to a contract fixed at construction (token, bond, jury, settlement, deploy-time clients) or the P-256 precompile; the bond calls nothing back |
| calls-loop, require-revert-in-loop | loops are bounded (5 jurors, 64 draw tries, 8 claims, 9 attesters or exclusions, the client list); a revert in a loop refuses the whole input |
| unsafe-typecast | narrowed values are block numbers, timestamps (uint64) or a tree slot at most 2^20 (uint32) |
| divide-before-multiply | equal-share splits take the remainder as total minus shares |
| missing-events-arithmetic | the accounting variables are public and move only in flows that emit events |
| non-reentrant-not-first | whenNotPaused only reads a flag, so the order with nonReentrant changes nothing |
| missing-zero-check | the jury takes only the settlement its bond names, which the bond constructor refuses as zero, so address zero reverts NotPaired (`test/unit/JuryRefusals.t.sol`) |
| unused-return | slashFor returns what the bond also emits in Slashed |

## Build and test

The compiler is solc 0.8.31 with via-IR, 200 optimizer runs and EVM
`osaka`, so the P256VERIFY precompile at `0x100` exists in tests
(`foundry.toml`). `deps.lock` pins OpenZeppelin Contracts v5.6.1 and
forge-std v1.9.7 by commit and tree hash; `tools/fetch_deps.py` clones them
into `lib/` and refuses any other tree.

```sh
cd nox/package/contracts
python3 tools/fetch_deps.py
forge build --no-lint
forge test
./tools/check.sh
```

`tools/check.sh` runs, in order: the dependency pins, `forge fmt --check`,
`forge build --deny warnings`, the ABI and layout drift check
(`tools/export.py --check`), the static checks (`named_tests.py`,
`pull_only.py`, `errors_tested.py`, `events_tested.py`,
`capture_sim.py --check`), the unit, fuzz and invariant suites, halmos
when installed, and `fee_cap_proof.py` when the z3 Python module is
installed.

With forge 1.8.6, the version `.github/workflows/nox-vyper.yml` installs
to build this reference, `forge build` stops with "aborting due to 112
linter warning(s)" unless given `--no-lint` or run with
`FOUNDRY_LINT_LINT_ON_BUILD=false`; `tools/check.sh` passes neither, and
halmos, which calls `forge build`, needs the environment variable.
The OS kind and view tables are held to the Vyper set, not to this
reference, by `nox/vyper/tools/kinds_parity.py`.

`spec/GAS.md` is written by `tools/gas_table.py`. Its deployment gas
and code sizes reproduce with forge 1.7.1 (forge 1.8.6 reports deployment
gas as 0). Call counts, and some medians and maxima, differ between runs
because the fuzz seed is not fixed.

The Vyper tests need the artifacts in `out/`; build them with
`forge build --no-lint` before running `nox/vyper/tools/run_tests.sh`.
