# Operations

This page covers deployment, the local devnet and the release check. The
repository sends no transaction to a public network: the deploy tools
print unsigned transactions, and the deployer sends them. `nox/vyper/tools/devnet.py`
sends only to a local anvil node at 127.0.0.1.

The Vyper set in `nox/vyper/src` is the only deployable set, and
`nox/vyper/tools/deploy_plan.py` (with `nox/vyper/tools/shield_plan.py` for the shielded
pool) is the only deploy path. The Solidity contracts in
`nox/package/contracts` are a test reference for the differential fuzz in
`tests/`, are never deployed, and have no deploy script; their timelock
and guardian roles exist only in that reference.
`nonos-ci/check-deploy-set.sh` fails if a deploy script names that
reference.

## Parts

- [Deploying the set and the shielded pool](operations-deploy.md)
- [The local devnet, the dev chain, the release check and continuous integration](operations-devnet.md)
