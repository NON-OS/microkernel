# NØNOS work contracts: lint, build and test

This page covers the lint kinds left out by design, the compiler and
dependency pins, and the commands that build and check the reference.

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
forge-std v1.9.7 by commit and tree hash; `nox/package/contracts/tools/fetch_deps.py` clones them
into `lib/` and refuses any other tree.

```sh
cd nox/package/contracts
python3 tools/fetch_deps.py
forge build --no-lint
forge test
./tools/check.sh
```

`nox/package/contracts/tools/check.sh` runs, in order: the dependency pins, `forge fmt --check`,
`forge build --deny warnings`, the ABI and layout drift check
(`tools/export.py --check`), the static checks (`named_tests.py`,
`pull_only.py`, `errors_tested.py`, `events_tested.py`,
`capture_sim.py --check`), the unit, fuzz and invariant suites, halmos
when installed, and `fee_cap_proof.py` when the z3 Python module is
installed.

With forge 1.8.6, the version `.github/workflows/nox-vyper.yml` installs
to build this reference, `forge build` stops with "aborting due to 112
linter warning(s)" unless given `--no-lint` or run with
`FOUNDRY_LINT_LINT_ON_BUILD=false`; `nox/package/contracts/tools/check.sh` passes neither, and
halmos, which calls `forge build`, needs the environment variable.
The OS kind and view tables are held to the Vyper set, not to this
reference, by `nox/vyper/tools/kinds_parity.py`.

`spec/GAS.md` is written by `nox/package/contracts/tools/gas_table.py`. Its deployment gas
and code sizes reproduce with forge 1.7.1 (forge 1.8.6 reports deployment
gas as 0). Call counts, and some medians and maxima, differ between runs
because the fuzz seed is not fixed.

The Vyper tests need the artifacts in `out/`; build them with
`forge build --no-lint` before running `nox/vyper/tools/run_tests.sh`.
