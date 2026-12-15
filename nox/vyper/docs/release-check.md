# Release check

`nox/vyper/tools/run_tests.sh` runs every test file; the suites below need a
node or an RPC endpoint and skip without one. A release is not cut until
each has run, with the result recorded in the table at the end.

| Suite | Enabled by | Command (from `nox/vyper`) |
|---|---|---|
| `tests/test_anvil_quote.py` | `NOX_ANVIL_RPC`, a local anvil | `anvil --hardfork osaka --port 8645`, then `NOX_ANVIL_RPC=http://127.0.0.1:8645 python3 -m pytest -q tests/test_anvil_quote.py`; again with `--hardfork prague` |
| `tests/test_fork_market.py` | `NOX_FORK_RPC`, and `NOX_FORK_BLOCK` set to a block from 26,574,147 on that the endpoint serves | `NOX_FORK_RPC=<url> NOX_FORK_BLOCK=<block> python3 -m pytest -v tests/test_fork_market.py tests/test_final_pin.py tests/test_deploy_plan.py` |
| `tests/test_final_pin.py` | `NOX_FORK_RPC` | the same command |
| `tests/test_fork_burn.py`, `tests/test_fork_wallet_publish.py` | `NOX_FORK_RPC` | `NOX_FORK_RPC=<url> python3 -m pytest -v tests/test_fork_burn.py tests/test_fork_wallet_publish.py` |
| `tests/test_devnet_tpm.py` | `swtpm`, `swtpm_setup`, `swtpm_localca` and the tpm2-tools on `PATH` | `python3 -m pytest -v tests/test_devnet_tpm.py` |
| `tests/test_devnet_flows.py` | `NOX_FORK_RPC`, `anvil` and the same TPM tools | `NOX_FORK_RPC=<url> python3 -m pytest -v tests/test_devnet_flows.py` |
| `tests/test_deploy_rehearsal.py` | `NOX_FORK_RPC`, `anvil` and `cast` | `NOX_FORK_RPC=<url> python3 -m pytest -v tests/test_deploy_rehearsal.py` |

On osaka, which has P256VERIFY (EIP-7951), the anvil suite checks that a
signed quote passes and each altered quote is refused. On prague, which
has none, it checks that the same signed quote is refused.

The fork suite deploys the thirteen contracts on the live $NOX as
`nox/vyper/tools/deploy_plan.py` plans them, passes the self-check, and buys a paid
listing with $NOX from a holder, twice: with and without the
final-implementation checks of the plan. Every fork test reads block
26,578,595 unless `NOX_FORK_BLOCK` names another (`tests/fork.py`), a block
after the final implementation (upgrade block in
`nox/vyper/tools/final_token_pin.json`, `deployed.upgrade_block`). On a block before
it the checked run skips unless `NOX_FINAL_BIN` names the creation code of
the final implementation. A transport fault (refused or dropped
connection, timeout, JSON-RPC error) is printed as an RPC fault and the
test runs once more; an assertion or a revert fails at once. The pin suite
runs `deploy_plan.final_ok` on the live token
and on four altered forks, each of which it must refuse.

`tests/test_deploy_plan.py`, run after the fork suites in one process,
deploys on the fork they left and reads it with no retry, so a public
endpoint that limits requests (HTTP 429) fails it. A local fork of the
endpoint answers every later read itself:
`anvil --port 8646 --fork-url <url> --fork-block-number 26578595`, then
`NOX_FORK_RPC=http://127.0.0.1:8646`.
A free public endpoint that limits requests also fails the fork market
run on a burst of storage reads; anvil then paces its own reads with
`--compute-units-per-second 60 --retries 20 --fork-retry-backoff 3000`.

The devnet flows test starts an anvil devnet of its own on a free local
port (chain 31337, osaka, the fork block above), runs the ten flows of
`devnet-flows.md` on it with a swtpm as the TPM, and stops it.

The deploy rehearsal test starts an anvil fork the same way and runs
`nox/vyper/tools/deploy_rehearsal.py` on it: the runbook of
`docs/nox/mainnet-deploy.md`, its thirteen `cast` lines sent to the local
node with the deployer impersonated, and the checks on each side.

## Record

| Date | Commit | Suite | Node | Result |
|---|---|---|---|---|
| 2026-12-06 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork osaka` | `1 passed` |
| 2026-12-06 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork prague` | `1 passed` (the quote refused) |
| 2026-12-06 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py` | mainnet fork at block 26,574,051, `NOX_FINAL_BIN` set | `6 passed` (both market runs, the four pin tests) |
| 2026-12-06 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py`, `test_deploy_plan.py` | mainnet fork at block 26,574,203, the live final token, no `NOX_FINAL_BIN` | `10 passed` |
| 2026-12-11 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork osaka` | `1 passed` |
| 2026-12-11 | the commit adding this row | `test_anvil_quote.py` | anvil 1.8.6, `--hardfork prague` | `1 passed` (the quote refused) |
| 2026-12-11 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py`, `test_deploy_plan.py` | anvil 1.8.6 as a local fork of mainnet at block 26,578,595 | `20 passed` (both market runs, the five pin tests, the thirteen plan tests) |
| 2026-12-11 | the commit adding this row | `test_fork_burn.py`, `test_fork_wallet_publish.py` | the same local fork | `2 passed` |
| 2026-12-11 | the commit adding this row | `test_devnet_tpm.py`, `test_devnet_flows.py` | swtpm 0.7.3, tpm2-tools 5.6; anvil 1.8.6 devnet on the same local fork | `8 passed` (the seven juror check tests, the ten flows) |
| 2026-12-11 | the commit adding this row | `test_deploy_rehearsal.py` | anvil 1.8.6 and cast 1.8.6 on a local fork of mainnet at block 26,578,595 | `2 passed` (thirteen creations at their planned addresses, 45 checks, 13 pins) |
| 2026-12-14 | the commit adding this row | `test_fork_market.py`, `test_final_pin.py`, `test_deploy_plan.py` | anvil 1.8.6, `--hardfork osaka`, as a local fork of mainnet at block 26,628,980, reads paced as above | `20 passed` |
| 2026-12-14 | the commit adding this row | `test_fork_burn.py`, `test_fork_wallet_publish.py` | anvil 1.8.6 as a local fork of mainnet at block 26,628,980 | `2 passed` |
| 2026-12-14 | the commit adding this row | `test_devnet_tpm.py`, `test_devnet_flows.py` | swtpm 0.7.3, tpm2-tools 5.6; anvil 1.8.6 devnet on a local fork of mainnet at block 26,628,980 | `8 passed` (the seven juror check tests, the ten flows) |
| 2026-12-14 | the commit adding this row | `test_deploy_rehearsal.py` | anvil 1.8.6 and cast 1.8.6 on a local fork of mainnet at block 26,628,980 | `2 passed` (thirteen creations at their planned addresses, 45 checks, 13 pins) |
