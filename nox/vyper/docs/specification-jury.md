# Jury

This page specifies `NoxJury`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxJury

Purpose: panels of five bonded machines, drawn by warmed bond, voting by
commit and reveal. The contract that opened a panel is told the final
verdict through its `onVerdict`.

State: panels (subject, round, state, draw block, windows, seat lock,
jurors, commits, votes, exclusions), the opener of each panel, decisions
of first panels, appeal links, `credit`, `held`, `totalCredit`, and the
draw queue (`queued`, `queueHead`, `queueTail`): every panel waiting for
a draw, in the order it opened.
Immutables: bond, settlement, up to four clients, token.

| Function | Caller | Effect |
|---|---|---|
| `open(kind, subject, exclude) -> bytes32` | settlement or a client | Opens a first panel and queues it, its draw block 5 blocks later inside the current epoch, or 5 blocks into the next when the epoch ends first; at most 9 exclusions. |
| `draw(jid, header)` | anyone | Only the oldest panel queued. After the draw block and in its epoch, seats five distinct jurors by the bond draw weights of that epoch start, from the seed of the draw block (`block_mix.vy`: up to 128 blocks after it, its RANDAO mix, field 13 of `header`, the RLP header of the block, which must hash to `blockhash(drawBlock)`, be one whole list and carry a zero difficulty; after that, `blockhash(drawBlock)`, with `header` empty), in at most 64 tries, through the bond `seat`; skips excluded machines and machines the bond does not report `drawable`. Past that epoch, or once the hash is older than 256 blocks, the draw block moves (as `open` sets it) and the panel stays first. Fewer than five seated fails the panel; either way the next panel queued may then be drawn. |
| `commitVote(jid, m, commit)` | juror operator | Within 2 days of the draw, commits `keccak256(abi_encode(jid, m, vote, salt))`. |
| `revealVote(jid, m, vote, salt)` | juror operator | In the following 2 days, reveals the vote. |
| `resolve(jid)` | anyone | After the reveal window, or once all five revealed. Fewer than 3 reveals: seats are settled, and a first panel in its first round is drawn once more, while a redrawn or appeal panel fails. Otherwise each outcome bit set by at least 3 reveals is set; the decision of a first panel is appealable for 2 days, an appeal panel is final at once. |
| `appeal(jid) -> bytes32` | anyone | Within the appeal window, pulls 5 seat locks and opens an appeal panel excluding the first panel exclusions and jurors. |
| `finalize(jid)` | anyone | After an unappealed window, makes the decision final and reports it. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

Jury minimum (review J2): `juryReady()` is true while `drawCount()` is
at least `MIN_JURY_MACHINES` (25); the bond `juryReady()` returns it. The settlement refuses
`buyEscrowed`, `challengeScore` and a bounty `post`, the registry
`challenge` and the proof bounty `post` and `postSealed` with
`"too few machines"` otherwise, each with one call to the bond, which
asks the jury. A panel
already open, and a contest of an order already held, are never refused:
they draw as before, and a panel that cannot seat five fails into the
refund its opener already pays.

`drawCount()`, worked out by the jury from the words the bond stores
(`drawCounts`), is the machines with draw weight when the epoch began, less
every one that lost its weight since. The bond records a machine once an
epoch, at its first loss (`downAt`): weight lost, taken back and lost again
is one machine out of the count, never one a time (`one_loss`,
`loss_bound`), so k machines lower the count by at most k. Until `genesisEnd`, the bond genesis
plus its `GENESIS_PERIOD`, which the jury reads from the bond at
construction, every machine counts; after it, only the machines that were
not on a genesis release when the epoch began, so the end of that period
drops the genesis machines from the count at once, with no call. A
reattest off a genesis release is not a loss; one onto a genesis release
counts as a loss of the other class, so the count stays at most the
machines a draw can seat in both regimes (`Formal/Nox/DrawCount.lean`,
`count_bound`), and exact when machines only lose weight (`lose_exact`). A machine weighs only while
its latest release counts. `prune(machineId)`, open to anyone, brings one
machine to the weight it should have now; `reattest` and every change of
bond, locks, status or warming do the same, and the draw prunes every
machine it skips as not drawable.

Concentration (`Formal/Nox/DrawCap.lean`). Every counted weight lies in
`[minBond, 6 minBond]`, so one machine beside 24 or more others holds at
most 6 / (6 + 24) = 1/5 of the draw (`share_fifth`). A draw seats only if
`drawCount()` is at least the number of exclusions plus `MIN_DRAWABLE`
(11), as each exclusion removes at most one counted machine; otherwise it
is SHORT and the refund path runs. With 11 or more machines it may seat,
one capped machine holds at most 6 / 16 = 37.5% of their weight
(`panel_floor`, `share_panel`). Seats are distinct, so one machine takes
at most one seat of five in any case. With no release refute pending, the
count split by class equals the machines a draw can seat
(`juryCount_eq`). Residual gap: a release refuted in the registry keeps
its machines in the count until each is pruned, by anyone or by a draw
that samples it, so until then the 6 / 16 bound can be exceeded among
the machines a draw can still seat.

`drawCount()` falls in the epoch a machine leaves, so after a seed is
public an owner whose exit brings the count below the floor turns that
draw SHORT. The seats cannot be moved this way; SHORT refunds the opener
as any failed panel does; and the exit costs the owner its place: its
bond stays held for `EXIT_DELAY` (21 days) after `requestExit` and the
machine cannot return to the draw, as no call takes an exiting machine
back to active.

When seats are settled, a juror keeps its seat by revealing a vote equal
to the outcome (or, with no decision, by revealing at all). The others
forfeit up to the seat lock from free bond through `forfeit`, shared by
the keepers' owners. An appeal that reverses the decision replaces it; one
that fails leaves the first decision final. Either refunds the deposit.
An appeal that upholds the decision pays the deposit to the appeal
the owners of the majority, the first taking the remainder. A failed first panel is
reported to its opener with `failed` set.

Views: `panelOf`, `decisionOf`, `clientOf`, `appealOf`, and the getters of
the state above.

Events: `JuryOpened`, `JuryDrawn`, `VoteCommitted`, `VoteRevealed`,
`Verdict`, `JuryFailed`, `Decided`, `Appealed`, `VerdictFinal`,
`SeatsForfeited`.

Reverts: `"not paired"`, `"not settlement"`, `"wrong state"`, `"unknown
jury"`, `"too early"`, `"too late"`, `"not operator"`, `"not juror"`,
`"already voted"`, `"bad reveal"`, `"zero address"`, `"nothing to
withdraw"`, `"not first"`, and the reasons of `nox_flow`.

| Constant | Value |
|---|---|
| panel size, majority | 5, 3 |
| draw delay | 5 blocks |
| epoch | 7,200 blocks (`bond_draw.vy`) |
| draw tries | 64 |
| commit, reveal and appeal windows | 2 days each |
| appeal deposit | 5 seat locks |
| outcome bits | 8 |
| `MIN_JURY_MACHINES` | 25 |
