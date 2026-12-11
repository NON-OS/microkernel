# ERC-4337 EntryPoint v0.8.0, for tests only

`EntryPoint-v0.8.0.json` holds the creation bytecode of the canonical
EntryPoint v0.8.0 and the part of its ABI the tests of the shielded pool call. The
tests deploy it on the local EVM of titanoboa and send the pool UserOperations
through it, so validation, execution, prefunds and refunds are the real
those of contract.

| | |
|---|---|
| Source | npm `@account-abstraction/contracts` 0.8.0, `artifacts/EntryPoint.json` |
| Tarball SHA-1 (npm `dist.shasum`) | `7633687d95a331fa6ba0aa788e9384308b00539c` |
| Tarball SHA-256 | `bb46b08a3f738a952d24a9e44c3f66148fa963c0e49ca6dce85d868d40be816c` |
| Artifact SHA-256 | `ee603c34a933e3e3d5143aa06fc6e0798f358c25377cfdc69e57a0d1d3d4c6fa` |
| Creation bytecode SHA-256 | `143e73b797efcaecc4c7530007ce247e2984fc8a8a8342a065bceea648290dc4` (24,176 bytes) |

`test_shield_pool.py` checks the last hash before deploying. Nothing here is
deployed anywhere; on a chain the pool is given the canonical EntryPoint
address at construction.
