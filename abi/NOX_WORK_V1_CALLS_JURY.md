# NOX work contracts: NoxJury

This page covers the calls, views, events and structs of the jury contract.

## NoxJury

    open(uint8 subjectKind, bytes32 subjectId, bytes32[] exclude)
         -> bytes32 juryId                      [settlement, client] 0x15e2331c
    draw(bytes32 juryId)                                            0x629374ab
    draw(bytes32 juryId, bytes header)                              0xa0f78c76
    commitVote(bytes32 juryId, bytes32 machineId, bytes32 commit)
                                                    [operator]      0xce5470d7
    revealVote(bytes32 juryId, bytes32 machineId, uint256 vote, bytes32 salt)
                                                    [operator]      0x8748cb63
    resolve(bytes32 juryId)                                         0x5c23bdf5
    appeal(bytes32 juryId) -> bytes32 appealId                      0xece1de44
    finalize(bytes32 juryId)                                        0x92584d80
    withdrawCredit(address to)                                      0x6c8cc9d9

Subject kinds: 1 bounty, 2 escrowed order, 3 score (the settlement),
4 release claim (the registry). A panel is drawn five blocks after it opens,
by bond weight among active machines with free bond for one seat lock,
seeded by the RANDAO mix of that block, proved by its RLP header for 128
blocks, and by its hash after. `vote` is a bitmask of up to eight bits; a bit
passes when three of the five set it. Commit and reveal windows are two days
each. A first panel with fewer than three reveals is drawn again once; any
other such panel fails, and the opener is told `failed`. A first panel
decision can be appealed within two days for a deposit of five seat locks;
the appeal panel excludes the first panel jurors and its decision is
final. The verdict reaches the opener through `onVerdict` at `finalize` or
when the appeal resolves. A juror keeps its seat by revealing the outcome,
or, on a panel that reaches no decision, by revealing at all; each other
juror forfeits up to one seat lock to those who kept theirs.

Views: `panelOf(bytes32) -> Panel` 0xb478794e, `decisionOf(bytes32) ->
Decision` 0x5c164624, `queueHead()` 0x96523644, `queued(uint256)`
0x9f0c3101 (only the panel queued at the head may be drawn),
`clientOf(bytes32)`, `appealOf(bytes32)`, `clients(uint256)`,
`credit(address)`, `held()`, `totalCredit()`, `nox()`, `bond()`,
`settlement()`.

Events:

    JuryOpened(bytes32 indexed juryId, uint8 subjectKind,
               bytes32 indexed subjectId, uint64 drawBlock)
    JuryDrawn(bytes32 indexed juryId, bytes32[5] jurors)
    VoteCommitted(bytes32 indexed juryId, bytes32 indexed machineId)
    VoteRevealed(bytes32 indexed juryId, bytes32 indexed machineId,
                 uint256 vote)
    Verdict(bytes32 indexed juryId, uint256 outcome, uint8 majority)
    Decided(bytes32 indexed juryId, uint256 outcome, uint64 appealEnd)
    Appealed(bytes32 indexed juryId, bytes32 indexed appealId,
             address appellant, uint256 deposit)
    VerdictFinal(bytes32 indexed juryId, uint256 outcome, bool reversed)
    SeatsForfeited(bytes32 indexed juryId, bytes32[] jurors, uint256 taken)
    JuryFailed(bytes32 indexed juryId)

Structs:

    Panel    { uint8 subjectKind; uint8 round; uint8 state; uint8 seated;
               uint8 revealed; uint64 drawBlock; uint64 commitEnd;
               uint64 revealEnd; bytes32 subjectId; uint256 seat;
               bytes32[5] jurors; bytes32[5] commits; uint256[5] votes;
               bytes32[] exclude; }
    Decision { uint8 state; uint64 appealEnd; address appellant;
               uint256 outcome; uint256 deposit; bytes32 appealId;
               address[] winners; }

Panel state: 1 open, 2 drawn, 3 resolved, 4 failed. Decision state:
0 none, 1 appealable, 2 appealed, 3 final.
