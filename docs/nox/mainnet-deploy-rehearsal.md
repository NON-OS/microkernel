# Deploying the NOX set: the rehearsal

How the steps of [Deploying the NOX set on mainnet](mainnet-deploy.md) are rehearsed against a local fork.

## Rehearsed

`nox/vyper/tools/deploy_rehearsal.py` runs [the deployment page](mainnet-deploy.md) whole against a
local anvil fork ([its docstring](../../nox/vyper/tools/deploy_rehearsal.py#L6 "anvil")): the commands of that page as written, the thirteen lines of
`send/COMMANDS.sh` with the deployer impersonated on the node
(`--unlocked` in place of `SIGNER`, so no key and no signed transaction
exists), and the checks on each side. It refuses any node that is not
anvil at 127.0.0.1 ([deploy_rehearsal.py](../../nox/vyper/tools/deploy_rehearsal.py#L13 "127.0.0.1")).

```sh
anvil --port 8547 --chain-id 31337 --fork-url "$RPC_URL"
python3 -I tools/deploy_rehearsal.py http://127.0.0.1:8547 rehearsal/ [CONFIG.json]
```

Run on 2026-12-12 on a fork of mainnet at block 26,613,937, with the
devnet values and a stand-in deployer and team: `plan` passed against the
live $NOX; `before` found the deployer at nonce 0 and the thirteen
addresses empty; the thirteen creations landed at their planned
addresses, one a block, for 34,299,127 gas; `after` passed its 45 checks
and returned thirteen pins, each the keccak-256 of the code the node
returns. With the mainnet `CONFIG.json` the same run gives the mainnet
addresses before anything is sent. `nox/vyper/tests/test_deploy_rehearsal.py`
repeats it at the devnet fork block (`nox/vyper/docs/release-check.md`).
