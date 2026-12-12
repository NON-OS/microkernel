# TPM challenge

This page specifies `NoxTpmChallenge`. The rules common to every contract,
and the deployment order, are in [`specification.md`](specification.md).

## NoxTpmChallenge

Purpose: machines join `NoxMachineBond` with no list and no founders; this
contract checks them after. Anyone may pay a fee to have a jury of bonded
machines decide whether a machine runs in a genuine TPM, and a machine
found not genuine, or silent, is slashed out. Its endorsement key may
then register again under a fresh id (`specification-bond.md`), so a
fake that took the key of a real TPM first does not shut that TPM out.

State: the open challenge per machine (challenger, fee, jury), the number
of challenges per machine, the machine of each open jury, `held`,
`credit`, `totalCredit`. Immutables: bond, jury, `juryFee`.

| Function | Caller | Effect |
|---|---|---|
| `challenge(machineId) -> bytes32` | anyone | While the bond reports enough machines for a jury (`juryReady`), for a machine with bond and no open challenge, pulls `juryFee` and opens a jury of subject kind 6 on `keccak256(abi_encode(machineId, n))` for its n-th challenge (at most 2^32), excluding the machine. |
| `audit(header) -> bytes32` | anyone | Once per epoch of 7,200 blocks, in the 256 blocks after its first block, opens a challenge with no fee on the machine `NoxMachineBond.sample` draws by draw weight for `keccak256(abi_encode(keccak256("NONOS.nox.audit.v1"), seed(first block), epoch))`, with the caller as challenger. `seed` is that of the jury draw (`block_mix.vy`): the mix of the block from `header` up to 128 blocks after it, its hash with `header` empty after that. |
| `onVerdict(juryId, outcome, failed, winners)` | jury | Applies the verdict, below. |
| `withdrawCredit(to)` | credit holder | Sends all the credit of the caller. |

What a juror checks, off chain with the machine, before voting: that its
endorsement certificate chains to a pinned TPM vendor root and its key is
the one the machine id was derived from, and that the machine answers
`TPM2_ActivateCredential` for a credential the juror made with
`TPM2_MakeCredential` to that endorsement key and the name of the
attestation key the bond holds, so that key lives in that TPM
(`userland/nsh_ek`). A contract cannot make the challenge itself: every
value it computes is public, so the answer would be.

The answer window is the commit window of the jury, 172,800 seconds from
the draw. A juror keeps sending its credential to the machine at the
endpoint its operator publishes, with retries, through that window, and
votes not genuine only on a wrong answer, a certificate that does not
chain, or no answer by the end of it. The juror side is
`userland/nsh_ek/src/juror.rs`: the first try at the draw, the gap between
tries doubling from 60 to 3,600 seconds, and the last 3,600 seconds of the
window kept to get the commit of the vote on chain, so silence is voted
169,200 seconds after the draw and never before. An appeal seats five
more jurors for another full window. Staying reachable is the duty of a bonded
machine: one down for more than two days when drawn loses its bond, and
its key may register again under a fresh id.

Verdict: bit 0 (`GENUINE`) set clears the machine. Without it, three or
more jurors who voted not genuine (`SLASH_VOTES`) slash it with
`slashFor`, half its bond to the challenger and half to the bonded
machines, unless it has no bond left. Either way the fee is split equally
among the owners of the jurors who voted with the outcome and the
remainder is burned. A panel that reached neither, and a failed jury,
burn the whole fee and leave the machine as it was, so a challenge always
costs the fee, and the machine may be challenged again.

The bond names this contract as its `tpmChallenge`: the only bond power it
holds is `slashFor`, used on a not-genuine verdict. It is no client of the
bond, so it locks and unlocks nothing. The jury takes it as a client
because the bond names it.

The audit makes the network check itself: a machine is checked in
proportion to its weight on juries even when no one challenges it, and the
caller, who cannot choose the machine, is paid only by finding a fake.

Refusals: "too few machines", "no bond", "pending", "too many
challenges", "not the audit window", "audited", "no draw weight", "not jury", "unknown jury", "nothing to withdraw", "zero
address", and "not paired" at deployment.
