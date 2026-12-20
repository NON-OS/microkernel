# Internal review of NoxTpmChallenge: the audit draw and its limits

This page holds the severity scale and findings T1 to T7.

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### T1 (Low, fixed) The builder of the seed block picked the audited machine

The seed was the hash of the first block of the epoch, and the weights it
lands on are fixed before that block exists. Whoever builds the block,
a validator or anyone else, can try hashes off chain and publish one that
draws the machine it wants: away from its own fakes, or onto a machine
of another party (T2). The independent review drew chosen machines of 27
in 2 to 79 hashes. The bound, what the lever is worth to a fake and to a
victim, and the fix the review proposed (`prevrandao` of a later block,
proved with its RLP header) are in [the audit seed](tpm-audit-seed.md).
Fix: the seed is the mix of the seed block, proved by `audit(header)`
(`block_mix.vy`, as for the jury, review J10); only after 128 blocks with
no proof is it the hash. A paid `challenge` of any machine stays open to
anyone whatever the seed. Tests:
`test_the_builder_grinds_the_seed_header_and_the_mix_draws`,
`test_an_epoch_with_no_proof_for_proof_blocks_falls_back_to_the_hash`.

### T2 (Low, was Medium) A genuine machine that is offline loses its whole bond

The specification treats a machine that does not answer as not genuine,
and the audit costs its caller nothing, so a machine that is down when
drawn is slashed in full, half to the caller. The answer window is now
the commit window: a juror retries through it, votes not genuine on
silence only at its end, and an appeal gives a second window
(`specification-tpm-challenge.md`). The key of a machine slashed this
way may register again under a fresh id (B10), so the machine loses its
bond, not its place; staying reachable is the duty of any bonded
validator. `userland/nsh_ek/src/juror.rs` implements the retries: a send
that fails is never a vote, tries follow after 60 seconds doubling to
3,600, and silence is voted only 169,200 seconds after the draw, the last
3,600 of the window kept to commit. `userland/nsh_ek_proofs` holds a
machine down for a day and a half to a genuine verdict, and an
unreachable one to at least 48 tries before the silent vote.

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
