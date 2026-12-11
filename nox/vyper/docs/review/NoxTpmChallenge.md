# Internal review: NoxTpmChallenge

Internal code review. See [audit scope](../audit-scope.md) for the scope
of an independent audit. The contracts have received no third-party
audit.

## Scope

| Item | Value |
|---|---|
| Commit | `82ef8a79f` (kernel-full main) |
| Files | `NoxTpmChallenge.vy`, `tpm_state.vy`, `tpm_challenges.vy`, `tpm_audit.vy` (333 lines), the interface `INoxTpmBond.vyi`, and the bond functions it calls (`juryReady`, `machineOf`, `slashFor`, `drawWeight`, `sample`) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | [TPM challenge](../specification-tpm-challenge.md); no Lean model |
| Tests | `tests/test_tpm_challenge.py` (9), `tests/test_tpm_audit.py` (3), `tests/test_tpm_split_panel.py` (5) |
| Audit-scope questions | 1, 2, 6 |

## Method

Line by line read of every external function and the internal functions
they reach; every path from `challenge` and `audit` to `onVerdict`
traced through `held` and `credit`; the audit seed read against the
draw tree it samples; the order of checks, writes and external calls
checked in each function; each test mapped to the finding it proves.
The juror check itself (`userland/nsh_ek`) runs off chain and was read
only for what a juror verifies.

## Surface

| Function | Caller | Effect |
|---|---|---|
| `challenge(machineId)` | anyone, with the jury fee, while the jury is ready | a jury of five that excludes the machine; one open challenge per machine |
| `audit()` | anyone, once per epoch of 7,200 blocks, in the 256 blocks after its first | a challenge at no fee on the machine the bond samples for the seed, the caller as challenger |
| `onVerdict(...)` | the paired jury only | GENUINE: cleared; three or more jurors on not genuine: `slashFor`, half the bond to the challenger; the fee split among the winners, the remainder burned; a panel that reached neither, and a failed jury, burn the fee |
| `withdrawCredit(to)` | a credit holder | credit sent |
| `challengeOf`, `audited`, `challengeCount`, `machineOfJury` | views | the open challenge, the epochs audited, the count per machine |

No owner, admin, pause, setter or upgrade path. The constructor refuses
a bond that does not name this contract as its `tpmChallenge`. The only
bond power it holds is `slashFor`; it locks nothing.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### T1 (Low) The proposer of the seed block can bias the audit draw

The audit seed is `keccak256(AUDIT_TAG, blockhash(seed_block), epoch)`
where `seed_block` is the first block of the epoch. Whoever proposes
or builds that block chooses its contents, so it can try many hashes
and publish the one that draws the machine it wants, or withhold the
block. It can steer the free audit of that day away from its own fakes,
or onto a machine of another party (see T2). The draw weights are those
of the epoch start, fixed before the seed block, so only the seed moves.
The bias holds only for the epochs whose first block the party produces,
and a paid `challenge` of any machine stays open to anyone. A seed from
a later `prevrandao`, or from several blocks, would narrow it. No test
covers it.

### T2 (Low, was Medium) A genuine machine that is offline loses its whole bond

The specification treats a machine that does not answer as not genuine.
Nothing on chain or in `userland/nsh_ek` defines how the jurors reach
the machine, how long it has to answer, or how often they retry; the
jurors must vote before the commit window closes, two days after the
draw. An honest machine that is down for that time when it is drawn by
the audit, or challenged, is slashed in full, half to the caller. The
audit costs the caller nothing, so this exposure exists every day for
the machine the seed draws. A stated answer window and a juror protocol
with retries are needed before deployment; the contract needs no change
for them.

Now stated: the answer window is the commit window, a juror retries
through it and votes not genuine on silence only at its end, and an
appeal gives a second window (`specification-tpm-challenge.md`). Since
B10 the key of a machine slashed this way may register again under a
fresh id, so an honest machine that was down loses its bond, not its
place. What is left is the duty of any bonded validator to stay
reachable. The juror side implements the retries
(`userland/nsh_ek/src/juror.rs`): a send that fails is never a vote, the
next try follows after 60 seconds doubling to 3,600, and silence is voted
only 169,200 seconds after the draw, the last 3,600 of the window being
kept to commit the vote. `userland/nsh_ek_proofs` holds a machine down
for a day and a half to a genuine verdict and an unreachable one to at
least 48 tries before the silent vote.

### T3 (Low) The owner of a drawn fake can audit it and keep half

The machine an audit draws is known from the seed block on, and the
first caller of `audit` in the window is the challenger. The owner of a
fake that is drawn can call `audit` first and take back half of its own
bond, so the penalty for a fake found by the audit is half the bond, as
B3 of `NoxMachineBond.md` states for a self-proved lie. The same holds
for a `challenge` the owner sends first, at the cost of the fee. Test:
`test_an_audit_challenges_the_drawn_machine_for_free` shows the caller
takes the slash.

### T4 (Note) A fake can leave before it is challenged

A challenge locks no bond, but the bond refuses `withdrawBond` while a
challenge of the machine is open (NoxMachineBond B13), so a verdict
always finds the bond of a machine challenged before it withdrew. A
machine that requested exit leaves the draw at the next epoch and can
withdraw 21 days later if nobody challenged it by then; its key then
moves to a fresh id. The weight it held while active is not
penalized after it leaves, as with attesters in `NoxReleaseRegistry.md`
R3.

### T5 (Note) An audit epoch can pass unaudited

`audit` reverts, and the epoch passes, when the drawn machine has a
challenge open, has no bond left (slashed or withdrawn after the epoch
began), when the jury is not ready, or when no one calls in the 256
blocks. Nobody is paid to audit a genuine machine, so callers are those
who expect a fake. A daily audit is a rate, not a guarantee.

### T6 (Note) Audit juries are unpaid

An audit carries no fee, so its winners share nothing. Jurors still
lose a seat lock for not revealing (`NoxJury.md` J4). The jury work of
an audit is paid only by that penalty.

### T7 (Note) Security rests on an honest majority of bonded stake

The jury of a challenge excludes only the challenged machine. A party
that holds most draw weight through fake TPMs can clear each of its
fakes in turn, and the challenger then loses the fee. The jury minimum
(`juryReady`, 25 machines) can be met by fakes alone. The per-machine
draw cap of J2 therefore bounds a party only for the fakes that have
been challenged and slashed. Against fakes not yet challenged, the set
rests on an honest majority of bonded stake, as `threat-model.md`
states; the bond cap and the bond a party risks bound how fast it gets
there.

### T8 (Note, fixed) A slashed fake spent the machine id

A not-genuine verdict left the machine id SLASHED, which no later
registration could use, so a fake under the `ekHash` of a real TPM shut
that TPM out for good. The key now moves to a fresh id on such a
verdict. See `NoxMachineBond.md` B10.

### T9 (Note) Fee and credit accounting

`held` rises by the fee at `challenge` and falls by the same fee at the
verdict: split among the winners, the remainder burned, or all of it
burned when the jury fails or the panel reached neither verdict (T12). Credits are zeroed before
the transfer in `withdrawCredit`, and `nox_flow.burn` reverts unless the
balance drops by exactly the amount. The contract holds exactly `held`
plus `totalCredit`. Tests: `test_a_fake_machine_is_slashed_for_the_challenger`,
`test_a_genuine_machine_is_cleared_and_may_be_asked_again`,
`test_a_failed_jury_burns_the_fee`.

### T10 (Note) Guards, pairing and reentry

One open challenge per machine, none on a machine with no bond or while
too few machines can be drawn; at most 2^32 challenges per machine, each
on a distinct jury subject. `_open` writes the challenge, the count and
`held` before it calls the jury. `challenge`, `audit`, `onVerdict` and
`withdrawCredit` are `@nonreentrant`. Only the jury delivers a verdict,
and only for a jury this contract opened. Tests:
`test_one_open_challenge_per_machine`,
`test_no_challenge_without_bond_or_jury`, `test_only_the_jury_delivers`,
`test_a_challenge_the_bond_does_not_name_is_refused`,
`test_one_audit_per_epoch_and_only_in_its_window`,
`test_no_audit_without_draw_weight`,
`test_the_bond_admits_with_no_list_and_its_challenge_slashes`.

### T11 (Note) The tests use a stub bond and a stub jury

Every test but the last of `test_tpm_challenge.py` runs against
`tpm_bond_stub.vy` and `jury_stub.vy`. The stub `sample` returns one
machine whatever the target, so no test checks that the audit draws by
weight, that it reads the tree of the epoch start, or that a challenge
runs through the real jury and bond to a slash. An end to end test
would close this.

### T12 (Medium, fixed) A minority of not-genuine votes slashed a genuine machine

Found by the independent review of the TPM challenge. The jury gives a
TPM challenge one bit, GENUINE, set only by three revealed votes, and
`onVerdict` slashed on any outcome without it. Two jurors who voted not
genuine, against two who voted genuine and one silent, slashed the
machine; with two silent, one such juror did. Jurors who cannot reach a
machine vote not genuine, so honest jurors alone could do it, and an
attacker needed two seats of five and one silent juror instead of three.
The challenger took half the bond.

A slash now needs three jurors who voted not genuine: `onVerdict` counts
the winners the jury hands it, one entry a juror who voted with the
outcome, against `SLASH_VOTES` (3, the same three the GENUINE bit needs).
A panel that reaches neither decides nothing: the whole fee is burned,
the bond stays, and the machine may be challenged again. The appeal path
hands over the winners of the final panel, so it holds the same rule. No
juror vote changes: genuine is still 1 and not genuine 0. Tests:
`test_a_split_panel_slashes_nobody_and_burns_the_fee` (three vote
patterns), `test_three_not_genuine_votes_slash_for_the_challenger`,
`test_three_genuine_votes_clear_the_machine`
(`tests/test_tpm_split_panel.py`, on the real bond, jury and TPM
challenge), and `test_fewer_than_three_not_genuine_votes_slash_nothing`
(`tests/test_tpm_challenge.py`).

What remains is in the jury: a juror whose vote differs from the outcome
forfeits its seat lock to those who match it, so in a split panel the
jurors who voted genuine still lose their seat locks to the minority,
though no machine is slashed.

## Open

- A split TPM panel still moves the seat locks of the jurors who voted
  genuine to the minority (T12); changing it is a change to the jury.
- The transport of T2: how a juror reaches the endpoint the operator
  publishes, and how the evidence a machine shows is authenticated on the
  way, are not written; `userland/nsh_ek/src/juror.rs` takes both from
  its caller. No OS component drives it yet.

## Residual assumptions

- A majority of bonded stake is genuine machines with honest jurors
  (T7).
- Jurors run the check of `userland/nsh_ek` against the pinned vendor
  roots, and the vendor roots certify only genuine TPMs.
- The jury and the bond as their own reviews state.
- $NOX transfers and burns move the exact amount.
