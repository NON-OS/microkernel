# nox/package

The Solidity reference implementation of the NØNOS work contracts, with
its generated ABI and storage layouts. The Vyper set in `nox/vyper` is the
version intended for deployment and is tested against this reference by
differential tests in `nox/vyper/tests`. Neither set is deployed on any
network, and neither has been audited.

The contracts use $NOX, the existing ERC-20 at
`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` on Ethereum mainnet. Its
implementation since block 26,574,147 is
`0x961df76e76c4455fb7580A5E0330F03e4C07d409`, which has no upgrade,
blacklist, pause or mint function; its Safe can only lower the 0% buy and
3% sell tax on the listed pair.

| Path | Content |
|---|---|
| `contracts/` | sources, tests, scripts and tools; see [contracts/README.md](contracts/README.md) |
| `contracts/spec/` | specification, invariants, threat model, economics, gas, governance, deployment |
| `abi/` | the ABI of each of the five contracts, written by `contracts/tools/export.py` |
| `layout/` | the storage layout of each contract, written by the same tool |

`python3 contracts/tools/export.py --check`, run from this directory after
a build, fails if `abi/` or `layout/` differs from the compiled contracts.
