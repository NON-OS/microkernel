# nox/vyper

The NOX contracts in Vyper: the product. This page is for someone building,
testing or checking them. The Solidity contracts in `nox/package` are the
reference behaviour and test oracle; the specification is the Lean module
`formal/Formal/Nox`, written first.

Nothing here is deployed on any network, and nothing here has been audited.

## What the contracts fix in code

- No owner, admin, timelock, guardian, pause, proxy, `selfdestruct` or
  delegate call. Every parameter is a constant or an immutable set at
  construction. A new version is a new deployment; the old one keeps every
  balance.
- The fee is 10% of each payment. Of the fee: 50% to the work pool (bonded
  machines, by verified work), 20% to the creator pool (by verified
  install), 30% to the address of the team, which only receives.
- Payouts are pulled. The cap on held funds doubles each whole year from
  deployment up to a ceiling, by time alone.

## Layout

| File | Role |
|---|---|
| `compiler.lock` | the compiler, pinned by wheel hash |
| `src/fee_split.vy` | the fee and its three parts |
| `src/nox_flow.vy` | token pulls that must arrive whole, and sends |
| `src/settle_ledger.vy` | credit, held funds, pools, the cap schedule |
| `src/settle_pools.vy` | credit withdrawal, pool claims and rolls |
| `src/settle_listings.vy` | signed listings backed by stake locked from the bond |
| `src/settle_orders.vy` | paid and escrowed purchases: buy, confirm, collect |
| `src/INoxMachineBond.vyi` | the bond functions the settlement calls |
| `src/NoxWorkSettlement.vy` | the settlement contract: the modules above, initialised once |
| `tools/check_no_privilege.py` | fails on any privileged or upgrade path |
| `tests/harness/` | test-only contracts: the modules initialised, a token, a bond |
| `tests/spec.py` | the Lean specification as a Python oracle |
| `tests/reference.py` | the Solidity reference deployed from its forge artifact, fee fixed at 10% |

## Build and test

```sh
cd nox/vyper
pip install --require-hashes -r compiler.lock
pip install -r tests/requirements.txt
python3 -I tools/check_no_privilege.py src/*.vy
python3 -m pytest -q -p no:cacheprovider tests
```

`test_differential.py` needs the reference built first
(`cd nox/package/contracts && python3 -I tools/fetch_deps.py && forge build
--no-lint`); without the artifact it is skipped, and CI does not build it
yet.

CI runs the same steps in `.github/workflows/nox-vyper.yml`.

## What the tests show

| Test | Property | Lean theorem |
|---|---|---|
| `test_fee_split.py` | the split equals the spec on 7,000 fuzzed amounts over all of `uint256` and 12 boundaries | `split_sum`, `team_bounds`, `creators_bounds`, `work_bounds`, `split_exact` |
| `test_ledger.py` | cap schedule, exact settlement credits, pull payouts, exact pool shares, rolls, fee tokens refused | `capAt_eq`, `settle_pays`, `withdraw_own` |
| `test_no_privilege.py` | the check passes `src/` and refuses 13 privileged patterns and 500 fuzzed stored-address gates; allows per-object roles | `caller_irrelevant`, `team_no_power` |
| `test_orders.py` | pairing with the bond, signed listings and refused statements, a paid install settled with the exact split, escrow by confirmation and by window, stake freed after delisting | `settle_pays` |
| `test_differential.py` | 200 random sequences of 30 calls run on the Vyper contract and on the Solidity reference: the same calls revert, and held funds, every non-team credit, the creator pool and weights, listings, orders and locked stake agree. The fee split is not compared: the reference splits 10/20/70 by design, the product 30/20/50 | `split_sum` pins the split |
| `test_ledger_invariant.py` | 300 random sequences of 40 calls: balance equals credit plus held plus pooled, held under the cap, team credit falls only on its own withdrawal | `reachable_solvent`, `reachable_held_le_cap`, `team_only_receives` |
