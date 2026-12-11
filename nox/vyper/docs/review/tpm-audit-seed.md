# The audit seed of NoxTpmChallenge (review T1)

Part of the [TPM challenge review](NoxTpmChallenge.md). It states how far
the builder of one block can steer the daily audit, what that costs an
honest machine and a fake, and the fix the independent review proposed.
The fix is not applied; whether T1 stays an accepted Low or takes it is a
decision before deployment.

## The seed

`audit()` draws one machine an epoch of 7,200 blocks:

    seed = keccak256(abi_encode(AUDIT_TAG, blockhash(E * 7200), E))
    machine = bond.sample(seed % bond.drawWeight())

`drawWeight` and `sample` read the draw tree as it stood when epoch `E`
began, so no call inside the epoch moves the weights the seed lands on.
`audited[E]` allows one audit an epoch, and the 256-block window holds
one seed block, so a caller has no second seed to choose from.

## The lever

The weights are fixed before block `E * 7200` exists. Whoever builds that
block can evaluate the draw off chain for every candidate header (any free
byte gives a new hash) and publish the one that draws the machine it
wants. Withholding the block is not needed, and the party need not be a
validator: a builder, or anyone who buys the slot, holds the same lever.

The independent review measured it on the real bond: three chosen
machines of 27 drawn in 2, 79 and 43 candidate hashes, and a third of the
weight kept out of every audit for five epochs with 8 hashes in all.
`test_the_builder_of_the_seed_block_picks_the_audited_machine`
(`tests/test_tpm_audit_world.py`) repeats it: the machine with the
smallest share of the draw, 1 in 109, is drawn with a ground hash.

## The bound

Let `q` be the probability that a party fixes the seed block of an
epoch: its share of proposals or of built blocks, or close to 1 for a
party that buys the slot each epoch. The price of a slot is not measured
here.

- Fakes. The audit hazard of the fakes of the party is multiplied by
  `1 - q`. One fake among `N` machines of equal weight is first audited
  after `N / (1 - q)` days on average: for `N = 100`, 100 days with no
  lever, 111 at `q = 0.1`, 143 at `q = 0.3`, and 1,000 at `q = 0.9`.
- Victims. A victim `V` is audited in an epoch with probability
  `q + (1 - q) w_V / W`. The party gains at most one free challenge an
  epoch it controls, on a machine of its choice; a paid `challenge` of
  `V` is open to it anyway, at the jury fee, and only one challenge of
  `V` can be open at a time.
- No second seed. The seed block is fixed and `audited[E]` allows one
  call, so the window of 256 blocks adds nothing to the lever.

The audit stays a rate on the machines the party does not control, and a
paid challenge reaches any machine whatever the seed.

## The proposed fix

Seed from the `prevrandao` of a fixed later block, `D = 32` blocks after
the epoch start, proved by the caller with the RLP header of that block
checked against `blockhash`. A builder or a slot buyer then has no lever,
and a proposer keeps only the costly one of withholding its block.

Its price is a dependence on the header encoding. A fork that changes how
a block hash is formed stops `audit()` for good, since the contract has
no setter; paid challenges go on. A prototype passed 23 tests on
synthetic headers in the independent review; it is not in the tree.

## What is tested

`tests/test_tpm_audit_world.py`, on the real bond, jury and TPM
challenge, against a model of the draw written from the specification:

- `test_the_audit_draws_the_machine_whose_weight_holds_the_seed`: the
  natural hash and three chosen ones, at both ends of the slot order and
  on a machine above the cap of six minimum bonds;
- `test_the_audit_reads_the_weights_of_the_epoch_start`: a machine that
  asks to exit after the seed block is still the one drawn;
- `test_a_machine_with_no_weight_has_no_range`: the ranges of the
  weighted machines tile the total, and machines still warming hold none;
- `test_the_builder_of_the_seed_block_picks_the_audited_machine`: the
  lever above.

Each mutation tried fails at least one test: `drawWeight` read from the
live tree, the seed taken from the next block or with `E + 1`, and the
slot lookup moved by one.
