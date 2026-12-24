# Private transfers: privacy

[Private NOX transfers](../private-transfers.md) · what each way of
submitting reveals, and what no way reveals.

## What no submission reveals

Which notes a transfer spends, who owns them, the asset of the transfer, value
and recipient inside the pool: the proof is zero knowledge, nullifiers are
unlinkable to the notes they spend, and every record has one shape (two
inputs, three outputs, 1,234 bytes of ciphertext in one layout:
[`NF0`](../../../nox/vyper/src/shield_record.vy#L27 "NF0"),
[`CM2`](../../../nox/vyper/src/shield_record.vy#L31 "CM2"),
[`NOTES`](../../../nox/vyper/src/shield_record.vy#L18 "NOTES")). Payment
ciphertexts use X-Wing (ML-KEM-768 with X25519), so they stay sealed while
either holds.

## What every transfer reveals

- Its public fields: fee, tip, any deposit or payout amount, the asset and
  the counterparty of a deposit or payout. Deposits and withdrawals move
  public tokens by nature.
- When it landed, and which root it proved against (`i`), which says the
  sender view of the pool was at least that recent.
- The sending account, and the network address it sent from to whatever
  node received it.

## By who sends

| Sender | Reveals in addition |
|---|---|
| The funded account of the user | that account address, balance, nonce, funding history and every other transaction it sends; the user gas-price habits (E-11) |
| A fresh account funded only from the pool (a withdrawal to it first) | the link between that withdrawal and this transfer |
| Any other account: a wallet service, a friend | nothing of the user on chain; the sender learns the record, which becomes public anyway, and when the user asked |

No sender can change the transfer: the 66 public words bind every field,
the ciphertext and the payee of the fee
([`words`](../../../nox/vyper/src/shield_statement.vy#L26 "words"),
[`c`](../../../nox/vyper/src/NoxShieldPool.vy#L113-L114 "keccak256")).

## Amounts on chain

No wallet submits to this pool yet: `NoxShieldPool` is not in the
deployment plan of the devnet, and its slot stays empty
([`userland/nonos_nox_config/src/deploy/devnet.rs:29`](../../../userland/nonos_nox_config/src/deploy/devnet.rs#L29 "NoxShieldPool")).
The pool itself moves public value only in units of 10^9 base units: every
deposit, payout, fee and tip is a count of units times that unit
([`UNIT`](../../../nox/vyper/src/shield_record.vy#L21 "UNIT"),
[`a_in`](../../../nox/vyper/src/NoxShieldPool.vy#L102 "a_in"),
[`send`](../../../nox/vyper/src/NoxShieldPool.vy#L122 "UNIT")).

## Dependencies

- **Zero knowledge of the transfer proof.** Format 8 of NON-OS/STARKs salts
  every leaf of every Merkle tree (NON-OS/STARKs 2e2563f), so no two proofs
  share a digest and a guessable amount cannot be tested offline against
  the opened paths of the proof. The privacy of the pool rests on it (risk P-1 in
  [risks](risks.md)).
- **The wallet randomness.** Every blinding and note secret comes from the
  platform CSPRNG; hiding is as good as that draw.
