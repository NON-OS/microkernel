# Security and threat model

This page lists what the contracts in `nox/vyper/src` assume, what each
party can and cannot do, and the known limits. Where a property rests on
an assumption rather than code, the page says so. Behaviour is specified
in `specification.md`; what a transaction makes public is in
`submitters.md`.

The Solidity contracts in `nox/package/contracts`, with their timelock
and guardian roles, are outside this model: they are a test reference for
the differential fuzz in `tests/` and are never deployed. No deploy path
in the repository names them (`nonos-ci/check-deploy-set.sh`); the only
deploy path is `nox/vyper/tools/deploy_plan.py` and `nox/vyper/tools/shield_plan.py`.

## Parts

- [Trust assumptions, parties, and the attacks and what stops them](threat-model-parties.md)
- [Known limits and what is out of scope](threat-model-limits.md)
