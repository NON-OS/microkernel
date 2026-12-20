# Work settlement

This page specifies `NoxWorkSettlement`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxWorkSettlement

Purpose: one escrow for what machines sell: listings, paid and escrowed
orders, pay-per-use channels, disputes and bounties, with a fixed fee.

State: `credit` and `total_credit`, `held` (escrowed payments, jury fees
and deposits), `pooled` (fee pools), per epoch and pool the pot and the
weights, listings, orders, channels, disputes and bounties. Immutables:
token, bond, jury, `team`, `genesis`, `cap_start`, `cap_ceiling`,
`juryFee`.

## Parts

- [The fee and ledger, listings and orders, channels](specification-settlement-orders.md)
- [Disputes and bounties](specification-settlement-disputes.md)
