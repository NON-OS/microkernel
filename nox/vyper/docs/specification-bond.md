# Machine bond

This page specifies `NoxMachineBond`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxMachineBond

Purpose: one TPM, one machine. A machine registers on a checked quote
while running a release that counts, and bonds $NOX behind every statement
its operator signs.

State: per machine (`Machine`): operator, owner, draw slot, attestation
count, status (`UNREGISTERED`, `ACTIVE`, `EXITING`, `CLOSED`, `SLASHED`),
exit time, attestation key, current release, bond, locked amount, reward
debt. Per attestation: the release and the registry anchor named. Totals:
`totalBonded`, `totalActiveBond`, `accRewardPerBond`, `reserved`,
`undistributed`, `credit`, `totalCredit`, the warming bond and its time,
and the draw tree (`bond_draw.vy`, a Fenwick tree over 2^20 slots).
Immutables: token, settlement, jury, registry, quote check, up
to three further clients, the TPM challenge, up to four genesis
releases, `minBond`, the deployment time, the cap start and ceiling.

A machine id is `keccak256(abi_encode(keccak256("NONOS.nox.machine.v1"),
ekHash))` until an id of `ekHash` is slashed or closed, and
`keccak256(abi_encode(keccak256("NONOS.nox.machine.v1"), ekHash, n))`
after n of them: every slash, whoever proves it, and every
`withdrawBond` moves the key to a fresh id, so a software key that
registered a real TPM key first does not shut that TPM out, however it
leaves (reviews B10, B13). The id left behind stays SLASHED or CLOSED,
with its history. `machineIdOf(ekHash)` returns the id now. A release id is `keccak256(abi_encode(keccak256("NONOS.nox.release.v1"),
image id, releaseSet))`, so a capsule set missing, extra or changed is
another release. A release counts when the registry `reproduced(anchor,
release)` is true, or, named with a zero anchor, when it is a genesis
release and fewer than 180 days have passed since deployment.

| Function | Caller | Effect |
|---|---|---|
| `register(r, posture, quote, sigR, sigS, amount) -> bytes32` | the operator in `r` | Requires nonzero operator and owner, the caller to be that operator, an unregistered machine, `amount >= minBond`, room under the cap, a solvent bond, a release that counts, and a quote that answers `sha256(abi_encode(keccak256("NONOS.nox.quote.v1"), chain id, bond, machine id, operator, refBlock, blockhash(refBlock)))` with `refBlock` one of the last 256 blocks. Assigns the next draw slot and pulls `amount`. |
| `reattest(machineId, image, anchorId, refBlock, posture, quote, sigR, sigS)` | operator | Records a new attestation on a fresh quote and makes its release current. |
| `topUpBond(machineId, amount)` | owner or operator | Adds to the bond of an active machine after harvesting its share; requires room under the cap and a solvent bond. Bond whose warmup has passed is warmed first; the warmup of bond still warming restarts with the new bond. |
| `warm(machineId)` | anyone | Moves warming bond into the draw 7 days after it was added. |
| `requestExit(machineId)` | owner | Harvests, takes the bond out of the draw and the reward base, starts the 21-day exit. |
| `withdrawBond(machineId)` | owner | After the exit time, with nothing locked, nothing owed to a jury seat and no TPM challenge of the machine open (`"challenged"`), closes the machine, credits its bond and moves its key to a fresh id. |
| `claimRewards(machineId)` | anyone | Moves the pending slash share to the credit of the owner. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |
| `proveEquivocation(a, sigA, b, sigB)` | anyone | Two signed statements with equal machine, kind, subject and seq and different bodies: slashes the machine, half to the caller. |
| `proveContradiction(s, sig)` | anyone | A signed statement naming an attestation the machine never made, or a release other than the one that attestation recorded: slashes the machine, half to the caller. |
| `slashFor(machineId, prover) -> uint256` | settlement or registry | Slashes on a verdict the caller received, half to `prover`. |
| `forfeit(losers, each, winners) -> uint256` | jury | Takes the seat of `each` from every loser: the part locked now, and the part still owed as debt taken when its bond frees; shares what is taken now equally over `winners`, and distributes the remainder. Releases the seats of the losers. |
| `seat(machineId, amount)` | jury | Seats a machine that is `drawable`: reserves `amount` against its epoch-start bond, locks what is free of it now, and records the rest as owed. |
| `unseat(machineId, amount)` | jury | Releases a seat: the part owed first, then its lock; the bond that frees then pays other seats owed. Does nothing for a slashed machine. |
| `settleOwing(machineId)` | anyone | Pays what the machine owes its seats from free bond into the seat locks, then takes its debt from forfeited seats and distributes it. |
| `lock(machineId, amount)` | settlement or a client | Locks more of the bond of an active machine; `amount` may not exceed the bond that is neither locked nor owed to a jury seat. |
| `unlock(machineId, amount)` | settlement or a client | Releases locked bond, which pays first what the machine owes its jury seats; does nothing for a slashed machine. |
| `prune(machineId)` | anyone | Brings the draw weight of a machine, and the jury count, to what they should be now: zero once its latest release stops counting (review J2). |

Views: `verifyStatement`, `solvent`, `machineOf`, `isActive` (active and
the release of the latest attestation still counts), `isClient`, `freeBond`,
`ownerOf`, `operatorOf`, `seatLock` (`minBond // 10`), `drawWeight`,
`sample` (on the draw tree as it stood when the current epoch began),
`drawCounts` (the stored words of the slots with weight, of those on a
genesis release and of the slots that left each class in the epoch, from
which the jury counts; `specification-jury.md`), `juryReady` (the jury `juryReady()`),
`genesis` and `GENESIS_PERIOD`,
`drawable` (active when the epoch began, on a release that counts, with
epoch-start free bond covering the seats reserved in the epoch and this
one), `owingOf` (seat bond owed and debt), `pendingRewards`, and the
getters of the state above.

Epochs are `EPOCH_BLOCKS` = 7,200 blocks. Every change of draw weight
(warm, exit, slash, forfeit) takes effect for draws from the next epoch;
the draw tree and the eligibility of each machine are read as they stood when
the current epoch began (`bond_draw.vy`, `Formal/Nox/DrawEpoch.lean`).

Draw weight (review J2, `bond_state._draw_weight`, `Formal/Nox/DrawCap.lean`):
a machine weighs `min(warmed bond, DRAW_CAP_MULT * minBond)` while it is
active, its warmed bond (bond less warming) is at least `minBond` and its
free bond is at least the seat lock, and nothing otherwise. Every change of
status, bond, warming, locks or owing brings its slot in the tree, and the
count of slots with weight, to that value (`_sync`). So every counted weight
lies in `[minBond, 6 minBond]` by construction. Release liveness and panel
exclusions depend on time, the registry and the panel, not on the machine:
the draw still checks them through `drawable` and the exclusion list, so a
counted machine can still be skipped at draw time.
Amounts in the epoch words are at most 2^96 - 1 (2^112 - 1 in the tree);
a larger one is refused (`"amount"`).

Statements are EIP-712 typed data under the domain name `"NONOS Bond"`,
version `"1"`, this chain and this contract: `Statement(bytes32
machineId,uint8 kind,bytes32 subject,uint64 seq,bytes32 body,bytes32
release,uint32 attestation)`. A signature is 65 bytes; an s above n/2 or a
v other than 27 or 28 is refused.

Events: `Registered`, `PostureAttested` (with every attestation),
`Reattested`, `BondChanged`, `ExitRequested`, `BondWithdrawn`,
`CreditWithdrawn`, `Slashed` (reason 1 equivocation, 2 contradiction, 3
`slashFor`), `Forfeited`.

Reverts: `"zero address"`, `"zero release"`, `"bad parameters"`,
`"quote check"`, `"already registered"`,
`"bond too small"`, `"over cap"`, `"insolvent"`, `"release not live"`,
`"stale ref block"`, `"unknown machine"`, `"not operator"`, `"not
owner"`, `"not active"`, `"not exiting"`, `"exit pending"`, `"still
locked"`, `"nothing warming"`, `"not warm"`, `"nothing to withdraw"`,
`"bad signature"`, `"not lying"`, `"nothing to slash"`, `"not slasher"`,
`"not locker"` (also the jury-only check of `forfeit`), `"not jury"`,
`"not drawable"`, `"still owed"`, `"amount"`, `"slot"`, `"target"`, and
the reasons of NoxQuoteCheck.

| Constant | Value |
|---|---|
| `EXIT_DELAY` | 21 days |
| `WARMUP` | 7 days |
| `GENESIS_PERIOD` | 180 days |
| clients, genesis releases | at most 4 each (the registry is client 0) |
| draw tree | 2^20 slots |
| `DRAW_CAP_MULT` | 6 (a draw weight counts at most 6 `minBond`) |
| `MIN_JURY_MACHINES` | 25 (NoxJury `juryReady`) |
