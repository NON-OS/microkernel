# NOX contracts: specification

This page specifies what the NOX contracts in `nox/vyper/src` do, contract
by contract, for a reviewer or an integrator. The behaviour is fixed in
code; the Lean modules under `formal/Formal/Nox` state it first, and the
tests in `nox/vyper/tests` hold the compiled code to them. Nothing here is
deployed, and nothing here has been audited (see `audit-scope.md`).

## The set

Seven contracts, deployed once, in this order, by `tools/deploy_plan.py`,
holding the existing $NOX token (`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`):

| # | Contract | What it holds |
|---|---|---|
| 1 | `NoxV4Openings` | nothing: Merkle openings and FRI folds of a proof |
| 2 | `NoxV4Verifier` | nothing: the STARK verifier of `nox_verify` v4 proofs |
| 3 | `NoxQuoteCheck` | nothing: the TPM quote, its binding and DMA posture |
| 4 | `NoxMachineBond` | machine bonds, slash shares, the jury draw weights |
| 5 | `NoxWorkSettlement` | listings, orders, channels, disputes, bounties, fee pools |
| 6 | `NoxJury` | panels of five bonded machines and their votes |
| 7 | `NoxReleaseRegistry` | release digests, attestations and challenges |

Each constructor checks its pairing with the others (an address must be the
planned contract, a code hash must match a pinned constant), and nothing
can change a pairing afterwards. `formal/Formal/Nox/Deploy.lean` lists
every contract state-changing functions and every call between
contracts. `tests/test_deploy_privilege.py` holds that table to the
compiled ABI.

## Invariants of the whole set

- No owner, admin, guardian, pause, proxy, `selfdestruct`, delegate call or
  setter. Every parameter is a constant or an immutable set at
  construction. `tools/check_no_privilege.py` refuses any such path, and
  the halmos check `check_no_caller_changes_parameters` covers every
  selector from any caller.
- Every external call that reaches another contract is `@nonreentrant`
  (`tools/check_reentrancy.py`).
- Payouts are pulled: a contract credits an address, and only that address
  withdraws.
- The token balance of each contract is always at least what it owes. The bond:
  bonds + credits + reserved + carried (`solvent()`); the settlement:
  credit + held + pooled; the registry: held + credit. The fuzzed
  invariant suites check this to the wei after every step.

## The token

The set holds $NOX and calls only its ERC-20 `transfer`, `transferFrom`
and `approve`. It relies on three properties, which `tools/deploy_plan.py`
and the fork test check: 18 decimals, a supply below 2^61 · 10^9 base
units, and transfers between an account and a contract of the set that
move exactly the amount asked (the token taxes only its listed Uniswap V2
pair). `formal/Formal/Nox/Deploy.lean` treats the token as outside the set:
no gate names it.


## Amounts in the shielded pool

The shielded pool (`docs/security/private-transfers.md`) counts $NOX in
units of 10^9 base units. It never rounds an amount, and never holds a
remainder:

- **Deposit.** A deposit (shield) whose amount is not a multiple of 10^9
  base units reverts: the call asserts `amount % 10**9 == 0`.
- **Unshield.** An unshield pays exactly `units · 10^9` base units.
- **Statement.** the statement of the pool takes `amount_in` and `amount_out`
  in units, and the pool multiplies by 10^9 when it moves tokens.
- **Wallet.** The wallet offers only multiples of 10^9 base units, and
  shows the user the remainder that stays in the public balance before
  they sign.

Each value is range-checked below 2^61 units. $NOX supply is below 2^61
units (checked by `tools/deploy_plan.py`), so one note can hold the whole supply, and the six
terms of the longest balance equation sum below the field modulus. $NOX supply at block 26,571,166 is
795,461,437,198,953,677 units, a 60-bit number (`economics.md`).
