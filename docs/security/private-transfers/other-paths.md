# Private transfers: aggregation and direct submission

[Private NOX transfers](../private-transfers.md) · the two paths beside the bundler path, and what each path reveals.

## 2. Permissionless aggregation

A user publishes a transfer package, the record and its transfer proof, on a
public channel reached over Nym or Tor. No registration exists, and any
channel that carries the package works. Anyone, a user included, can collect
N packages, prove the aggregate, and submit the batch:

- as a UserOperation through path 1, the pool paying, when within the cap; or
- directly, calling `settle` from their own account. The pool pays each
  transfer fee and tip to the payee bound in `D`, in the same transaction,
  so the submitter is repaid without trusting anyone.

What the aggregator learns: the records, which become public on chain, and
the time and network address at which each package arrived; Nym or Tor
hides the address. It cannot change a transfer, redirect a payout or take
the tips of another payee: every byte of a record is in its `d`, and `payee` is in
`D`. A competing aggregator that lands the same transfer first makes the
the batch revert of other on a spent nullifier. That risk falls on aggregators,
not users.

A user waits for an aggregator up to a deadline the wallet fixes (proposed:
ten minutes, the grid the current pool uses), then submits alone by path 1
or path 3.

## 3. Direct submission, and what it reveals (E-11)

A user can call `settle` with a batch of their own from any funded account.
Deposits always use this path, since the sender of a deposit is public by nature.
A direct submitter reveals:

- the sending address, its balance, nonce, funding history and every other
  transaction it has sent or will send;
- the gas price and timing it chose;
- its IP address to the RPC it used, unless it sends over Tor or Nym.

A wallet uses this path for deposits, and for transfers only when the user
chooses it after being told the above.

## What the other paths still reveal

| Leak | Why it remains | Mitigation |
|---|---|---|
| Submitter or package network address | it has to reach some node | Tor or Nym (`net.anon`), a fresh circuit per package |
| Timing | a deposit followed closely by a similar withdrawal links them; a batch shows its members were ready together | wallet delays, the fixed deadline grid |
| Public amounts at the boundary | deposits and withdrawals move public tokens | round amounts, split withdrawals |
| Fee and tip | public fields | the wallet quantises both |
| Which note was spent | not revealed | nullifiers are unlinkable to leaves |
| Asset and recipient inside the pool | not revealed | every record has one shape: 2 inputs, 3 outputs, the same ciphertext sizes |

**Liveness.** the holder of a note can spend one note in two batches. The second
reverts on a spent nullifier, at the cost of its submitter. On path 1 that costs
the reputation of the pool with bundlers that do not use revert-protected
submission; the contract cannot prevent it. If bundlers throttle the pool,
paths 2 and 3 remain.
