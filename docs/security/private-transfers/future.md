# Private transfers: future designs

[Private NOX transfers](../private-transfers.md) · designs measured and set
aside, and what each would have to meet to return. Neither is in the pool.

## Batching

One proof for many transfers, settled together, cuts the per-transfer
share of the proof calldata and the verifier execution. A version of
the pool with a keccak frontier measured 190,000 to 232,000 gas per
transfer at 32 per batch, with the verifier modelled (measured before G1,
not re-measurable: that code is gone). It was removed
because each transfer now proves its own insert from the current root:
a batch needs one proof that chains the inserts, and someone to collect
transfers into it. To return it must cost the single-transfer path nothing,
need no coordinator anyone must trust, and keep every transfer able to
settle alone.

## The pool as its own ERC-4337 account

Public bundlers could carry transfers with the pool paying gas from fees
inside each proof, so no user needs a funded account. ERC-7562 caps a
UserOperation validation at 500,000 gas, and validation would include the
proof check. The share of the pool itself of validation measured about 161,000 at
one transfer, leaving the verifier about 335,000, while NON-OS/STARKs puts a
the floor of transparent verifier at about 400,000 to 450,000. It was removed:
to return the verifier must fit the cap with the share of the pool, and execution
after validation must be unable to fail, which an earlier version held with
a call-gas floor and a gas reserve.
