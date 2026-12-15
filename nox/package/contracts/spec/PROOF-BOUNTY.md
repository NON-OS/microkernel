# NoxProofBounty

A reward for work a jury re-checks: either a proof of a sealed Lean
statement (`lake build` and `check_axioms`), or a solution to tests sealed
to the drawn jurors. Source: `nox/package/contracts/src/NoxProofBounty.sol` and `src/proof/`.
It is a client of NoxMachineBond and NoxJury, fixed in both at
construction. Its invariants (P1 to P25) are in
[INVARIANTS.md](INVARIANTS.md).

## Flow

1. `post(statement, reward, commitEnd, revealEnd)`: `commitEnd > now`,
   `revealEnd >= commitEnd + MIN_REVEAL` (1 day), `reward > 0`.
   `statement` is the hash of the sealed statement bundle. The jury fee and
   the claim lock (`seatLock`) in force are fixed on the bounty, and
   `reward + juryFee` is pulled whole. `bountyId = keccak256(PROOF_BOUNTY_TAG,
   chainid, contract, poster, nonce)`.
2. `commit(bountyId, machineId, commit)`: the operator of the machine, before
   `commitEnd`, once per machine, at most `MAX_CLAIMS` (8) claims. The
   commit is `keccak256(PROOF_COMMIT_TAG, bountyId, machineId, proofHash,
   salt)`, and the claim lock is locked in the bond until the bounty
   closes.
3. `reveal(bountyId, machineId, proofHash, salt)`: the operator, between
   `commitEnd` and `revealEnd`, opening its own commitment once. Because
   each commitment names its machine and every commitment precedes every
   reveal, a revealed proof cannot be claimed by another machine.
4. `judge(bountyId)`: anyone, from `revealEnd`. With no reveal, reward and
   fee return to the poster (`Unmet` reason 1). Otherwise a jury of subject
   kind 5, excluding every claimant, judges bit i as claim i passing.
5. Verdict: the jury fee is split equally among the winning jurors,
   remainder to the treasury. The earliest revealed claim whose bit is set
   is credited the whole reward (`Won`). With none, the reward returns to
   the poster (`Unmet` reason 2). A failed jury returns reward and fee to
   the poster (`Unmet` reason 3). Every claim lock is released.

A failed proof is not slashed. The winner pays no protocol fee.

## Sealed tests

`postSealed(vaultCommit, ...)` posts a bounty whose tests are known only to
the jurors drawn to judge it. `vaultCommit` is `Ids.vault(bountyId,
vaultHash, vaultKey)`, made with the id the call returns.

1. The operator of a machine publishes an X25519 key with `setSealKey`.
2. Claims are committed and revealed as above, at most 7, because vote
   bit 7 (`SEAL_FAILED_BIT`) is reserved.
3. Once `judge` has opened the jury and the panel is drawn, the poster
   calls `seal(bountyId, panelId, wraps)` before the panel commit window
   closes, once per panel. Wrap i is the vault key wrapped to juror i
   seal key, exactly `WRAP_LEN` (80) bytes, or empty for a juror with no
   key. An appeal panel is sealed the same way under its own id. The
   contract stores only `keccak256(abi.encode(wraps))` and emits the wraps.
   A wrap is `eph_pk[32] | ChaCha20-Poly1305(vaultKey)[32] | tag[16]`,
   keyed by `keccak256("NONOS.nox.vault.wrap.v1" | X25519 shared | eph_pk |
   juror_pk)` with a zero nonce and `bountyId | panelId` as associated data
   (`userland/nonos_nox_chunks/src/vault_wrap.rs`).
4. Each juror opens its wrap, runs the tests on every revealed claim and
   sets bit i for claim i passing, or bit 7 when its wrap does not open.
5. If the first panel was never sealed, or the final verdict sets bit 7,
   the reward is split equally among the revealed claimants' owners,
   remainder to the treasury, and never returns to the poster
   (`Defaulted`). A jury that fails on an unsealed bounty does the same,
   with the jury fee to the treasury. A sealed bounty whose jury fails
   returns reward and fee to the poster.

The contract cannot read a wrap: a poster that seals garbage is caught by
the jurors' bit 7, and a juror that leaks its tests is not caught on chain.

## Governance

Constructor: `(nox, bond, jury, treasury, timelock, guardian, juryFee)`.
The timelock sets the jury fee for later posts (`setJuryFee`) and lifts a
pause. The guardian or the timelock pauses `post`, `postSealed` and
`commit`; reveals, judging, sealing, verdicts and withdrawals are never
paused. There is no cap on what it holds.

## Interface

`nox/package/contracts/src/interfaces/INoxProofBounty.sol`; ABI `nox/package/abi/NoxProofBounty.json`,
storage layout `nox/package/layout/NoxProofBounty.json`, both written by
`nox/package/contracts/tools/export.py`.
