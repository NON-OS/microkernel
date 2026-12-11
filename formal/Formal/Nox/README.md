# NOX settlement in Lean

Part of [the kernel model](../../README.md). The money of `nox/vyper`: the
settlement ledger (`Ledger.lean`), and the contracts above it.

The money of `nox/vyper` as one ledger state machine (`Ledger.lean`): credit,
held funds, the work and creator pools and the token balance, under calls
that hold, settle, refund, pay a pool share and withdraw.

- `split_sum`, `team_bounds`, `creators_bounds`, `work_bounds`, `split_exact`:
  the fee is 10% of a payment rounded down, and its parts are 50% work, 20%
  creators and 30% team, each within one wei of the exact share (work within
  1.8 wei, from the rounding of the other two), summing to the fee exactly.
  `no_overflow`: the contract `uint256` arithmetic does not overflow.
- `step_solvent`, `reachable_solvent`: for every set of distinct addresses,
  their credit plus everything held and pooled is covered by the balance,
  after every call from deployment.
- `capAt_mono`, `capAt_eq`, `reachable_held_le_cap`: the cap on held funds
  doubles every whole year up to a ceiling and never shrinks, the contract
  overflow-free formula equals it, and held funds never exceed it. The
  contract reads the clock from `block.timestamp`; the start (at least 1)
  and the ceiling are immutables the deployer fixes at construction.
- `shr_eq_div`, `shl_fits`, `capAt_le_ceiling`, `capAt_saturates`,
  `capAt_saturates_by_256` (`Cap.lean`): the right shift of the EVM equals
  division for every shift amount, the left shift runs only when its result
  fits a word, and the cap stays at the ceiling once it reaches it, at the
  latest 256 years after deployment.
- `lock_only_lockers`, `lockers_fixed`, `locked_le_bond`, `paired_unique`,
  `unpaired_cannot_lock` (`BondPair.lean`): only the settlement and the jury
  the bond names at construction lock or unlock stake, no call changes who
  they are, locked stake never exceeds the bond, and since the settlement
  constructor refuses a bond that does not name it, a bond pairs with one
  settlement only.
- `majority_decides_bit`, `majority_decides`, `no_quorum_no_verdict`,
  `bits_sum`, `jury_fee_conserved` (`Jury.lean`): bit `b` of a verdict is
  set when at least three of the five revealed votes set it; three equal
  votes are the verdict whatever the other two say; fewer than three
  revealed votes give none; the jury fee shared among the winners loses
  nothing, the remainder under one wei per winner going to the team.
- `accept_records`, `no_second_accept`, `one_claim_per_context`,
  `distinct_machines_distinct_tags`, `contexts_independent`, `tag_not_leaf`,
  `statement_release_live` (`Anon.lean`): what an anonymous proof states. A
  bonded machine leaf `H [LEAF, secret, release]` is under the root of the bond,
  its release is published, and the tag of the claim is `H [TAG, secret, ctx]`.
  The contract accepts a tag once; one machine has one tag per context; with
  a collision-free `H` (a hypothesis of each theorem that needs it, never an
  axiom) distinct machines and distinct contexts give distinct tags and no
  tag is a leaf. That a tag reveals nothing of the secret is a property of
  the hash and the proof system and is not claimed.
- `kind_restricted`, `leaf_binds`, `weeks_independent`, `keys_independent`,
  `tag_not_key` (`V4.lean`): what two statements of `nox_verify` v4
  (NON-OS/STARKs at a41bb8bb0dac) state about their public words. An
  attestation names a kernel, capsule or bootloader slot whose leaf, public,
  binds one context digest and kind. The weekly tag of an activity claim differs
  across weeks and across keys and is never a key commitment, given a
  collision-free compression, taken as a hypothesis, never an axiom.
- `caller_irrelevant`, `team_no_power`, `withdraw_own`, `team_only_receives`,
  `settle_pays`: parameters are fixed at deployment and no call returns new
  ones; every call but a withdrawal has the same outcome whoever makes it; a
  withdrawal reaches the credit of only the caller; the credit of the team only grows
  unless it withdraws; a settlement credits the team exactly its 30%.
- `held_exact`, `esc_solvent`, `never_stuck`, `refund_whole`,
  `settles_once` (`Escrow.lean`, `EscrowInv.lean`, `EscrowRun.lean`):
  `NoxChunkEscrow.vy` over the ledger, each order with the deadline its terms
  carry; a proven bad chunk marks the order disputed and `refund` pays it. In every reachable state the
  ledger is solvent and holds exactly the open orders' amounts, so a release
  or refund of an open order never reverts for want of funds; a refund
  credits the whole amount to `refundTo` with no fee; a
  released or refunded order never changes again.
- `bounty_balance`, `bounty_held`, `bounty_cover`, `payout_whole`,
  `closes_once`, `no_proof_refund`, `default_pays_claimants`
  (`Bounty.lean`, `BountyInv.lean`, `BountyRun.lean`): the money of
  `NoxProofBounty.vy` (`proof_judging.vy` `onVerdict`, `_default`; `proof_state.vy`
  `_share`, `_close`), which has no timelock, guardian or `setJuryFee`. The balance is the total credit plus what is held (P14 of
  `PROOF-BOUNTY.md`); what is held is the reward and fee of every bounty not
  closed (P15); any set of distinct addresses holds at most the total
  credit; every closing credits exactly the reward and the fee; a closed
  bounty never changes; nothing revealed refunds the poster (P8); a default
  pays only claimants, jurors and the treasury (P22, P24). Since review
  T1 the code burns what these models (and `Bond.lean` `distribute`) credit
  the `treasury` parameter: the models keep it as an address that is
  credited and never acts, and the code sends that amount to no address,
  so the balance, held and cover results carry over with that credit
  removed from the total.
- `orders_solvent`, `orders_held`, `refund_whole`, `closes_once`
  (`Orders.lean`, `OrdersInv.lean`, `OrdersRun.lean`): purchases and their
  contests, as `settle_orders.vy` and the order half of `settle_disputes.vy`
  move money. In every reachable state the ledger is solvent and holds
  exactly every held order price and the price of every contested order and
  jury fee; a verdict that refunds credits the buyer the whole price, with
  the jury fee too when the jury failed; a paid or refunded order never
  changes again, so a paid order has no refund.
- `fwd_own`, `fundFrom_exact`, `sweep_exact`, `fwd_inv`, `fwd_solv`
  (`Forwarder.lean`): `NoxDepositForwarder.vy`, one deposit address per
  order. No call moves the deposit balance of an order but its own;
  `fundFrom` takes exactly the amount it funds, as `fund` does from the
  buyer; `refund` sweep credits exactly what is left there, never for a
  delivered order (the model allows the sweep without the contract
  deadline check, so it covers more runs than the contract has); and every
  call keeps the escrow invariant and solvency, so the escrow results
  hold with the forwarder.
- `weight_cap`, `weight_floor`, `share_bound`, `share_fifth`,
  `share_panel`, `panel_floor`, `juryCount_eq` (`DrawCap.lean`): review J2.
  A draw weight is the warmed bond capped at six minimum bonds and only
  while the machine could take a seat, so every counted weight lies in
  `[m, 6 m]`; one machine beside 24 others holds at most 1/5 of the draw,
  and among 11 or more a panel can seat at most 6/16. With no release
  refute pending, the count split by genesis class equals the slots a draw
  can seat, at the end of the genesis period included.
- `count_bound`, `lose_exact` (`DrawCount.lean`): the jury count of
  `jury_state._draw_count` over the epoch words of `bond_draw.vy`, with
  every slot free to lose, join or move between classes in the epoch, is
  at most the slots a draw can seat in both regimes (genesis releases
  counting or not), and exact when slots only lose weight.
- `one_loss`, `loss_bound` (`DrawCount.lean`): the epoch records a slot at
  most once whatever it does, so k slots that lose and retake weight any
  number of times lower the count by at most k.
