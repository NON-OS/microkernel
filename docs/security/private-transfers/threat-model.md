# Private transfers: threat model

[Private NOX transfers](../private-transfers.md) · each party, what it can
do, and what stops it.

| Party | Can | Cannot, and why |
|---|---|---|
| Anyone with a copy of a proof | send it first | change it: the words bind every field and the payee; a copy settles the same transfer, paying the same payee |
| A racing sender | land a transfer first, so another made against the same count reverts "stale" ([`stale`](../../../nox/vyper/src/NoxShieldPool.vy#L95 "stale")) | make the loser lose funds: the nullifiers of the loser are not spent, and it re-proves against the new root; the race costs the racer a whole transfer |
| The holder of a note | spend it once | spend it twice: its nullifier is marked in the same step it is checked ([`spend`](../../../nox/vyper/src/shield_spend.vy#L16-L18 "spend")); nor spend a real note as a zero-value dummy, since dummy nullifiers use their own tag |
| A payout recipient that is a contract | refuse the payout | make the transfer revert or spend its gas: the payout passes 2,300 gas (ETH, plus the stipend of a call with value) or 60,000 (token), and a refusal is credited, then paid by a claim that passes 100,000 gas ([`pay`](../../../nox/vyper/src/shield_payout.vy#L26 "gas"), [`TOKEN_GAS`](../../../nox/vyper/src/shield_payout.vy#L13 "TOKEN_GAS"), [`CLAIM_GAS`](../../../nox/vyper/src/NoxShieldPool.vy#L43 "CLAIM_GAS")) |
| A token holder | approve and deposit NOX | deposit another token: the asset must be ETH or the NOX fixed at deployment ([`asset`](../../../nox/vyper/src/NoxShieldPool.vy#L106 "asset")) |
| The submitter of a deposit | deposit its own funds | deposit those of someone else: the counterparty must be the sender, and ETH sent must equal the deposit ([depositor](../../../nox/vyper/src/NoxShieldPool.vy#L109-L110 "depositor")) |
| A re-entering contract | call back during a payout | re-enter `settle` or `claim`: both hold the reentrancy lock ([`settle`](../../../nox/vyper/src/NoxShieldPool.vy#L58-L59 "nonreentrant"), [`claim`](../../../nox/vyper/src/NoxShieldPool.vy#L126-L127 "nonreentrant")); payouts come after every state change |
| The deployer | choose the verifier and the token | change anything afterwards: no owner, setter, pause or upgrade; the empty root is a constant ([`EMPTY_ROOT`](../../../nox/vyper/src/shield_ring.vy#L22 "EMPTY_ROOT")). The choices are checkable: the verifier by its code hash ([`__init__`](../../../nox/vyper/src/NoxShieldPool.vy#L51 "codehash")) against NON-OS/STARKs' build, the token as $NOX at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`, after its final upgrade (see [no admin](admin.md)) |
| A broken proof system | accept a false statement | nothing the pool can catch; soundness is NON-OS/STARKs' bound, at least 100 provable bits per layer (risk S-1) |
| A node or RPC | censor, delay, lie about state | settle a false transfer: the pool checks on chain; a lie costs the user a failed proof, not funds |

What the pool trusts: the EVM, keccak256, the verifier code it pins, the
NOX token plain ERC-20 behaviour, and the soundness of the transfer relation.
