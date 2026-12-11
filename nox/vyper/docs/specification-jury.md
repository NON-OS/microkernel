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
| `draw(jid)` | anyone | Only the oldest panel queued. After the draw block and in its epoch, seats five distinct jurors by the bond draw weights of that epoch start, from the hash of the draw block, in at most 64 tries, through the bond `seat`; skips excluded machines and machines the bond does not report `drawable`. Past that epoch, or once the hash is older than 256 blocks, the draw block moves (as `open` sets it) and the panel stays first. Fewer than five seated fails the panel; either way the next panel queued may then be drawn. |
| `commitVote(jid, m, commit)` | juror operator | Within 2 days of the draw, commits `keccak256(abi_encode(jid, m, vote, salt))`. |
| `revealVote(jid, m, vote, salt)` | juror operator | In the following 2 days, reveals the vote. |
| `resolve(jid)` | anyone | After the reveal window, or once all five revealed. Fewer than 3 reveals: seats are settled, and a first panel in its first round is drawn once more, while a redrawn or appeal panel fails. Otherwise each outcome bit set by at least 3 reveals is set; the decision of a first panel is appealable for 2 days, an appeal panel is final at once. |
| `appeal(jid) -> bytes32` | anyone | Within the appeal window, pulls 5 seat locks and opens an appeal panel excluding the first panel exclusions and jurors. |
| `finalize(jid)` | anyone | After an unappealed window, makes the decision final and reports it. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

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
