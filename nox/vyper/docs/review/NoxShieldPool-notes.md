# Internal review of NoxShieldPool: notes, sound checks and open points

This page holds notes S11 to S15, what the review checked and found sound,
and what stays open or assumed. The severity scale is on
[the findings page](NoxShieldPool-findings.md#findings).

### S11 (Note) NoxV4Verifier is not the verifier of the pool

The pool calls `verify(bytes,uint256[66])`; `NoxV4Verifier` has another
signature, another statement and `RELEASES_FUNDS = False`. Nothing in the
pool reads `RELEASES_FUNDS` of its verifier, so the rule that no answer
below 100 bits moves funds is enforced by no code for the pool.

### S12 (Note) What the pool leaves to the verifier

The root index is not a public word, proof bytes pass through untouched,
and the chain id enters unreduced. With a sound verifier none of these
lets a note be spent twice; the nullifiers prevent it.

### S13 (Note) Privacy statements and the record

`privacy.md` lists the asset of a transfer both as hidden and as shown;
it is shown, a header field of every record. `submitters.md` does not
say that a refused payout leaves a public credit and needs a public
claim, nor that fee and tip are public on every transfer.

### S14 (Note) A payee that cannot take 2,300 gas makes the proof useless

Fee and tip go by `send`; a payee contract that needs more makes
`settle` revert, and the transfer must be proved again.

### S15 (Note) Credits and claims log nothing

A recipient whose payout was refused has no event to find its credit.

## Checked and found sound, given a sound verifier

- Replay: a proof is refused on another chain, pool, payee, recipient,
  amount, fee, tip, asset, commitment, nullifier, root or ciphertext.
- A copied proof settles the same transfer to the same payee and
  recipient; a deposit proof serves only its depositor.
- Both nullifiers are checked and marked before the verifier call; one
  nullifier twice in a record is refused.
- The root ring overwrites exactly the root that leaves the window.
- Values below 2^61 times 10^9 stay below 2^91; `msg.value` must equal
  the ETH deposit; no rounding.
- `settle` and `claim` hold the lock and finish their writes before any
  external call; a token that calls back is refused.
- A sender cannot starve a token payout into a credit.
- No owner, no setter, no upgrade path.

## Open

- A verifier of the statement of the pool, its program image, and a real
  proof (the one thing to read first). The pool is not part of the
  thirteen contracts the mainnet package deploys.
- S2 to S4 before any deployment of a pool.

## Residual assumptions

- A sound verifier of the documented relation, at 100 provable bits.
- $NOX moves exact amounts.
