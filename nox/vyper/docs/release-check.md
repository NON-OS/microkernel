# Release check

`tools/run_tests.sh` runs every test file; the three suites below need a
node or an RPC endpoint and skip without one. A release is not cut until
each has run, with the result recorded in the table at the end.

| Suite | Enabled by | Command (from `nox/vyper`) |
|---|---|---|
| `tests/test_anvil_quote.py` | `NOX_ANVIL_RPC`, a local anvil | `anvil --hardfork osaka --port 8645`, then `NOX_ANVIL_RPC=http://127.0.0.1:8645 python3 -m pytest -q tests/test_anvil_quote.py`; again with `--hardfork prague` |
| `tests/test_fork_market.py` | `NOX_FORK_RPC`, and `NOX_FORK_BLOCK` set to a block from 26,574,147 on that the endpoint serves | `NOX_FORK_RPC=<url> NOX_FORK_BLOCK=<block> python3 -m pytest -v tests/test_fork_market.py tests/test_final_pin.py tests/test_deploy_plan.py` |
| `tests/test_final_pin.py` | `NOX_FORK_RPC` | the same command |

On osaka, which has P256VERIFY (EIP-7951), the anvil suite checks that a
signed quote passes and each altered quote is refused. On prague, which
has none, it checks that the same signed quote is refused.

The fork suite deploys the seven contracts on the live $NOX as
`tools/deploy_plan.py` plans them, passes the self-check, and buys a paid
listing with $NOX from a holder, twice: with and without the plan
final-implementation checks. `tests/test_fork_market.py` defaults to block
26,571,166 (`grep -n NOX_FORK_BLOCK tests/test_fork_market.py`), which
precedes the final implementation (upgrade block in
`tools/final_token_pin.json`, `deployed.upgrade_block`); on such a block the
checked run skips unless `NOX_FINAL_BIN` names the final implementation
creation code. The pin suite runs `deploy_plan.final_ok` on the live token
and on four altered forks, each of which it must refuse.

## Record

| Date | Commit | Suite | Node | Result |
|---|---|---|---|---|
| 2026-12-06 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork osaka` | `1 passed` |
| 2026-12-06 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork prague` | `1 passed` (the quote refused) |
| 2026-12-06 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py` | mainnet fork at block 26,574,051, `NOX_FINAL_BIN` set | `6 passed` (both market runs, the four pin tests) |
| 2026-12-06 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py`, `test_deploy_plan.py` | mainnet fork at block 26,574,203, the live final token, no `NOX_FINAL_BIN` | `10 passed` |
