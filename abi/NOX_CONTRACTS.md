# NOX contracts

This page names the NOX token and the contracts that hold it. The full
specification of the contract set is `nox/vyper/docs/specification.md`; its
interface to the OS is [NOX_WORK_V1.md](NOX_WORK_V1.md) and
[NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md).

## The token

$NOX is the ERC-20 at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` on
Ethereum mainnet. Since block 26,574,147 its proxy runs the final
implementation `0x961df76e76c4455fb7580A5E0330F03e4C07d409`
(`NONOS_NOX_FINAL`): no upgrade path, no blacklist, no pause, no mint. Its
3-of-5 Safe (`0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc`) can only lower the
0% buy and 3% sell tax on the listed pair. No contract in the set deploys a
token of its own.

The implementation runtime code, source commit, compiler settings and
upgrade transaction are pinned in `nox/vyper/tools/final_token_pin.json`.
`nox/vyper/tools/deploy_plan.py` refuses mainnet $NOX unless the code behind
the proxy matches that pin, read on chain. The source is
`contracts/token/src/NOXTokenFinal.sol` in NON-OS/SmartContracts.

## The contract set

The contracts in `nox/vyper/src`, compiled with Vyper 0.4.3
(`nox/vyper/compiler.lock`), are the set intended for deployment. None is
deployed. No contract has an owner, admin, pause, proxy or setter: every
parameter is a constant or an immutable set at construction
(`nox/vyper/tools/check_no_privilege.py`, the halmos run in
`nox/vyper/tools/run_halmos.sh`, and `formal/Formal/Nox/Deploy.lean` for the
deployment call graph).

| Contract | Role |
|---|---|
| `NoxMachineBond` | one TPM, one machine: bonds in $NOX, slashes on proof or on the verdict of a client, the jury draw weights |
| `NoxQuoteCheck` | the TPM quote, its binding to the kernel measurement and the DMA posture; the bond accepts only this code hash |
| `NoxWorkSettlement` | listings, paid and escrowed purchases, pay-per-use channels, disputes, bounties and the fee pools |
| `NoxJury` | panels of five bonded machines, commit and reveal, appeal |
| `NoxReleaseRegistry` | release digests attested by machines that rebuilt them, challengeable |
| `NoxV4Verifier`, `NoxV4Openings` | the STARK verifier of `nox_verify` v4 proofs |
| `NoxShieldPool` | private NOX transfers against a pinned verifier |

`NoxV4Verifier` reports `PROVABLE_BITS` 78 against `FUNDS_THRESHOLD_BITS`
100, so `RELEASES_FUNDS` is false and no contract moves funds on its answer.

Every payment through the settlement carries a 10% fee
(`nox/vyper/src/fee_split.vy`, held to `formal/Formal/Nox/Fee.lean`): 50% to
the work pool, 20% to the creator pool, 30% to one team address that only
receives. Payouts are credits their holders withdraw.

The set has not been audited.

## Earlier contracts

Eight Solidity contracts were deployed on mainnet in 2026 under the same
Safe, before the Vyper set. They are not part of the system: no contract in
the Vyper set calls them, and the tables of the OS name none of them. Their
address list is retired from the tree, and
`scripts/check_old_nox_addresses.py` fails the static checks when any
tracked file names one of them, as hex text in either case, as a byte array
or as raw bytes. On mainnet the OS pins only the token proxy, to its
implementation and code hash (`userland/nonos_nox_config`).
