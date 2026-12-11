# nox/package

The Solidity reference implementation of the NØNOS work contracts, with
the generated ABI and storage layout of each contract. These Solidity
contracts are test references for the differential fuzz against the Vyper
set in `nox/vyper/tests`, and they are never deployed. The Vyper set in
`nox/vyper`, deployed by `nox/vyper/tools/deploy_plan.py`, is the only
deployable set; it has no owner, admin, timelock or guardian. There is no
deploy script for the Solidity set.

The reference contracts are written for $NOX, the existing ERC-20 at
`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` on Ethereum mainnet. Its
implementation since block 26,574,147 is
`0x961df76e76c4455fb7580A5E0330F03e4C07d409`, which has no upgrade,
blacklist, pause or mint function; its Safe can only lower the 0% buy and
3% sell tax on the listed pair.

| Path | Content |
|---|---|
| `contracts/` | sources, tests and tools; see [contracts/README.md](contracts/README.md) |
| `contracts/spec/` | specification, invariants, threat model, economics, gas, the governance roles of the reference |
| `abi/` | the ABI of each of the five contracts, written by `contracts/tools/export.py` |
| `layout/` | the storage layout of each contract, written by the same tool |

`python3 contracts/tools/export.py --check`, run from this directory after
a build, fails if `abi/` or `layout/` differs from the compiled contracts.
