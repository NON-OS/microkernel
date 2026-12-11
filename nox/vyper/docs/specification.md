# NOX contracts: specification

This page specifies what the NOX contracts in `nox/vyper/src` do, contract
by contract, for a reviewer or an integrator. The behaviour is fixed in
code; the Lean modules under `formal/Formal/Nox` state it first, and the
tests in `nox/vyper/tests` hold the compiled code to them. Nothing here is
deployed, and nothing here has been audited (see `audit-scope.md`).

## The set

Nine contracts, deployed once, in this order, by `tools/deploy_plan.py`:

| # | Contract | What it holds |
|---|---|---|
| 1 | `NoxToken` | NOX v2, a plain fixed-supply ERC-20 |
| 2 | `NoxClaim` | the whole v2 supply, paid out by balance snapshot |
| 3 | `NoxV4Openings` | nothing: Merkle openings and FRI folds of a proof |
| 4 | `NoxV4Verifier` | nothing: the STARK verifier of `nox_verify` v4 proofs |
| 5 | `NoxQuoteCheck` | nothing: the TPM quote, its binding and DMA posture |
| 6 | `NoxMachineBond` | machine bonds, slash shares, the jury draw weights |
| 7 | `NoxWorkSettlement` | listings, orders, channels, disputes, bounties, fee pools |
| 8 | `NoxJury` | panels of five bonded machines and their votes |
| 9 | `NoxReleaseRegistry` | release digests, attestations and challenges |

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

## Token and claim

`NoxToken` has `transfer`, `transferFrom` and `approve`, and nothing else
that changes state. Its whole supply, below `MAX_SUPPLY` (2^61 · 10^9 base
units), is created once, to `NoxClaim`.
`NoxClaim.claim(account, amount, proof)` pays `amount` to `account` once,
when the leaf `keccak256(keccak256(abi.encode(account, amount)))` folds
with sorted pairs to the root fixed at deployment. The root is the old
the balances of token at one snapshot block; `tools/snapshot_root.py` refuses
balances that do not sum to the old total supply. Unclaimed v2 stays in the
claim contract permanently. `Token.lean`: `transfer_keeps_sum`,
`reachable_backed`, `claimed_once`.

## Verifier

`NoxV4Verifier.verify` checks one `nox_verify` v4 attestation proof (field
Goldilocks with the quadratic extension X² = 7, radix-8 FRI, DEEP, a keccak
transcript) against nine public words and the attestation program image.
Both halves are pinned: the image by keccak256, and `NoxV4Openings` by its
code hash. The verifier reverts on any proof it refuses and holds no state.
`PROVABLE_BITS` is 78 (the round errors summed) and `FUNDS_THRESHOLD_BITS` is 100, so
`RELEASES_FUNDS` is False. No contract in the set moves funds on this
the answer of verifier.

## Machine bond

A machine is one TPM. `register(registration, posture, quote, r, s,
enrolProof, amount)` admits it when all of these hold:

1. The endorsement key hash and attestation key are under one of up to four
   enrolment roots fixed at deployment.
2. `NoxQuoteCheck` accepts the quote. Its extraData must equal
   `BLAKE3("nonos.attest.bind.v4" ‖ challenge ‖ registry_root ‖
   release_set ‖ vendor ‖ enforcing ‖ grants ‖ identity)`. The challenge
   binds a reference block from the last 256 blocks, the chain id, the
   the address of the bond, the machine and its operator. The PCRs must match the
   image, and the P-256 signature (EIP-7951) must verify under the
   attestation key.
3. Device DMA is confined: vendor 1 to 4, enforcing, no unconfined grant,
   and no device in an identity domain.
4. The release, `keccak256(abi.encode(RELEASE_TAG, image, release_set))`, is
   one of the genesis releases (during their first 180 days only) or one
   the registry reports reproduced.
5. The amount is at least the minimum bond and stays within the cap.

The cap is `min(ceiling, start · 2^years)` from deployment, with time as
the only input. `reattest` moves a machine to a new release by the same
rules. An exit takes 21 days with nothing locked. Bond takes part in jury
draws only after a 7-day warm-up. Anyone may prove equivocation or
contradiction from two EIP-712 statements. That slashes the whole bond:
half goes to the prover, half is shared over active bond. Only the
settlement and the registry lock and slash, and only the jury forfeits.

## Settlement, jury, registry

The settlement takes 10% of each payment. Of that fee, 50% goes to the work
pool, 20% to the creator pool and 30% to the team address, which only
receives (`Fee.lean`). It runs signed listings backed by locked bond, paid
and escrowed orders, pay-per-use channels with cumulative vouchers,
disputes and bounties. The jury draws five distinct bonded machines by
weight. Votes are committed, then revealed; three votes decide. Each
the seat lock of juror is a tenth of the minimum bond, and losing jurors forfeit
theirs. An appeal costs five seat locks and is final. The registry counts a
release once three independent attesters' windows pass unchallenged, or
once a jury upholds it. A challenge the jury upholds as not reproducing
slashes the attesters of the release.

## Amounts in the shielded pool

The shielded pool (`docs/security/private-transfers.md`) counts NOX v2 in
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

Each value is range-checked below 2^61 units. the supply of v2 is below 2^61
units (`MAX_SUPPLY`), so one note can hold the whole supply, and the six
terms of the longest balance equation sum below the field modulus. The supply of the old token at block 26,571,166 is
795,461,437,198,953,677 units, a 60-bit number (`economics.md`).
