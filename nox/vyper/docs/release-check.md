# Release check

`tools/run_tests.sh` runs every suite; three need a node and skip without
one. A release is not cut until each of them has run, with the result
recorded below.

| Suite | Enabled by | Command (from `nox/vyper`) |
|---|---|---|
| `tests/test_anvil_quote.py` | `NOX_ANVIL_RPC`, a local anvil | `anvil --hardfork osaka --port 8645` then `NOX_ANVIL_RPC=http://127.0.0.1:8645 python3 -m pytest -q tests/test_anvil_quote.py`; again with `--hardfork prague` |
| `tests/test_fork_market.py` | `NOX_FORK_RPC` (and `NOX_FORK_BLOCK`, a block the RPC serves); on a block before 26,574,147, `NOX_FINAL_BIN` lets the `[True]` run upgrade the fork first | `NOX_FORK_RPC=<url> NOX_FORK_BLOCK=<block> NOX_FINAL_BIN=<out-upgrade-final.bin> python3 -m pytest -v tests/test_fork_market.py tests/test_final_pin.py` |
| `tests/test_final_pin.py` | `NOX_FORK_RPC` | the same command |

On osaka, which has P256VERIFY (EIP-7951), the anvil suite checks that a
signed quote passes and each altered quote is refused. On prague, which has
none, it checks that the same signed quote is refused.

## Record

| Date | Commit | Suite | Node | Result |
|---|---|---|---|---|
| 2026-12-06 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork osaka` | `1 passed` |
| 2026-12-06 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork prague` | `1 passed` (the quote refused) |
| 2026-12-06 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py` | mainnet fork at block 26,574,051, `NOX_FINAL_BIN` set | `6 passed` (both market runs, the four pin tests) |
| 2026-12-06 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py`, `test_deploy_plan.py` | mainnet fork at block 26,574,203, the live final token, no `NOX_FINAL_BIN` | `10 passed` |
