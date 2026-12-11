# Proof bounty

This page specifies `NoxProofBounty`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxProofBounty

Purpose: a reward behind a sealed Lean theorem statement, or behind hidden
tests sealed to the drawn jurors; bonded machines commit to work, reveal
it, and a jury re-checks each claim. The Vyper port of
`nox/package/contracts/src/NoxProofBounty.sol` (spec
`nox/package/contracts/spec/PROOF-BOUNTY.md`) without its timelock,
guardian, pause and `setJuryFee`; its money is
`formal/Formal/Nox/Bounty.lean`.

State: bounties keyed by `keccak256(abi_encode(PROOF_BOUNTY_TAG, chainid,
contract, poster, nonce))` (poster, statement, reward, jury fee, claim
lock, commit and reveal ends, state, claim count, revealed bits, up to 8
claimants, commitments and proof hashes, sealed-tests flag, jury id),
`postNonce`, `bountyOfJury`, `sealKey` per machine, `sealOf` per panel,
`held`, `credit`, `totalCredit`. Immutables: token, bond, jury,
`juryFee`. Bounty states: none, open, judging, closed.

| Function | Caller | Effect |
|---|---|---|
| `post(statement, reward, commitEnd, revealEnd) -> bytes32` | anyone | Requires `commitEnd` in the future, `revealEnd >= commitEnd + 1 day`, a nonzero reward; fixes the jury fee and one seat lock as the claim lock on the bounty and pulls `reward + juryFee`. |
| `postSealed(vaultCommit, reward, commitEnd, revealEnd) -> bytes32` | anyone | The same, for tests sealed to the jurors; `vaultCommit` is `keccak256(abi_encode(VAULT_TAG, bountyId, vaultHash, vaultKey))`. |
| `commit(bountyId, machineId, commit)` | machine operator | Before `commitEnd`, once per machine, at most 8 claims (7 with sealed tests): records `keccak256(abi_encode(PROOF_COMMIT_TAG, bountyId, machineId, proofHash, salt))` and locks the claim lock in the bond. |
| `reveal(bountyId, machineId, proofHash, salt)` | machine operator | From `commitEnd` to before `revealEnd`, opens the commitment of the machine once. |
| `judge(bountyId) -> bytes32` | anyone | From `revealEnd`: with nothing revealed, closes the bounty and credits the poster reward and fee (`Unmet` 1); otherwise opens a jury of subject kind 5 that excludes every claimant. |
| `setSealKey(machineId, key)` | machine operator | Publishes the X25519 key of the machine for sealed tests. |
| `seal(bountyId, panelId, wraps)` | poster | For a judging sealed-tests bounty, once per panel (its first panel or the appeal panel), while the panel is drawn and before its commit end: each wrap is 80 bytes for a juror with a key and empty otherwise; stores `keccak256(abi_encode(wraps))`. |
| fallback | poster | Serves `seal(bytes32,bytes32,bytes[5])` (0x58df6d38), the call of the OS, whose calldata equals `seal`; any other calldata reverts. |
| `onVerdict(juryId, outcome, failed, winners)` | jury | Applies the verdict, below, and closes the bounty. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

A verdict credits or burns exactly the reward and the fee (`payout_whole`). A
failed jury returns both to the poster (`Unmet` 3). Otherwise the jury fee
is shared equally by `winners`, the remainder burned (review T1); the
earliest revealed claim whose bit is set is credited the reward to its
the owner of the machine (`Won`); with none, the reward returns to the poster
(`Unmet` 2). A sealed-tests bounty whose first panel was never sealed, or
whose verdict sets bit 7, shares the reward equally among the revealed
claimants (to their owners), the remainder burned (`Defaulted`); a failed jury on
such an unsealed bounty does the same, and the fee is burned (`Burned`).
Every closing unlocks each claim lock.

Vyper has no static array of `bytes`, so `seal` takes a tuple of five
`Bytes[80]`, which the ABI encodes as `bytes[5]` but names
`seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))`; the fallback
serves the selector of the OS. For the same reason `Sealed` carries the five
wraps as five `bytes` fields (`wrap0` to `wrap4`) where the reference has
one `bytes[5]`.

Views: `bountyOf`, `SUBJECT_PROOF`, `MAX_CLAIMS`, `MIN_REVEAL`,
`SEAL_FAILED_BIT`, `WRAP_LEN`, and the getters of the state above.

Events: `Posted`, `Committed`, `Revealed`, `Judging`, `Won`, `Unmet`,
`Defaulted`, `SealKeySet`, `Sealed`, `Credited`, `CreditWithdrawn`.

Reverts: `"not paired"`, `"zero address"`, `"too few machines"` (`post`,
`postSealed`; review J2), `"bad windows"`, `"zero
reward"`, `"wrong state"`, `"too late"`, `"too early"`, `"too many
claims"`, `"not operator"`, `"already claimed"`, `"not claimant"`,
`"already revealed"`, `"commit mismatch"`, `"not jury"`, `"unknown
jury"`, `"not sealed tests"`, `"not poster"`, `"not its panel"`,
`"already sealed"`, `"bad wrap"`, `"no such function"`, `"nothing to
withdraw"`, the reasons of the bond on a lock, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| jury subject kind | 5 |
| claims per bounty | 8, 7 with sealed tests |
| shortest reveal window | 86,400 s |
| seal failed bit | 7 |
| wrap length | 80 bytes |
