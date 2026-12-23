# 0.9.4 privacy of the depth 26 pool

What the wallet of 0.9.4 hides and what it shows when it pays through the
depth 26 pool on mainnet (NON-OS/shielded-pool `cbbec04`, pinned in
[`userland/nonos_nox_config/src/deploy/mainnet.rs`](../../../userland/nonos_nox_config/src/deploy/mainnet.rs)). Part of
[privacy.md](privacy.md). The design of
[private transfers](../../security/private-transfers.md) is another pool,
not deployed; its privacy page does not describe this one.

## What anyone can read on chain

- A deposit. The wallet sends the `approve` and `pay` calls from the public
  account of the user (`userland/shield_pool_wallet/README.md`). The token
  moves in public, so the account, the asset and the amount are seen. The
  `Pay` log adds the commitment of the note and its 1186-byte payment
  ciphertext ([`userland/shield_pool_chain/src/pay.rs`](../../../userland/shield_pool_chain/src/pay.rs)).
- A private send, an insert of pending notes or a withdrawal. The wallet
  signs the settle with the same account and sends it itself; no relayer
  and no bundler stands in between
  ([`userland/capsule_wallet_nonos/src/wallet/shield/pool_spend.rs`](../../../userland/capsule_wallet_nonos/src/wallet/shield/pool_spend.rs)). So the
  chain shows which account sent each spend, and when. After a settle the
  wallet says so: "It links this account to the payment."
  ([`userland/capsule_wallet_nonos/src/wallet/shield/apply_confirmed.rs`](../../../userland/capsule_wallet_nonos/src/wallet/shield/apply_confirmed.rs)).
- The `Transfer` log of each spend: a record of 1506 bytes, the one size
  the reader takes, and at most four queue indices
  ([`userland/shield_pool_chain/src/transfer.rs`](../../../userland/shield_pool_chain/src/transfer.rs)).
- A withdrawal pays a public account, so that account and the amount it
  receives are seen. Bundlers carry one only for a pool with a stake; at
  zero stake the account of the user sends it
  ([`userland/capsule_wallet_nonos/src/wallet/shield/pool_view.rs:90`](../../../userland/capsule_wallet_nonos/src/wallet/shield/pool_view.rs#L90 "bundlers_serve")).

## What the record is meant to hide

Who is paid and how much, inside the pool. That is a property of the
proof and record of NON-OS/shielded-pool at the pinned commit. This
repository holds the wallet that builds them, not a proof of what they
hide, and claims it no further than that.

How well it hides depends on how many notes the pool holds: a spend hides
among them. The pool on mainnet is new and the release publishes no count
of its notes, so 0.9.4 makes no claim on the size of that set.

## What a node learns

- Every read goes over Tor or Nym, never direct
  (`userland/capsule_shield/README.md`, Network).
- The wallet reads every `Pay` and `Transfer` log of the pool from its
  first block, not the logs of one account
  (`userland/shield_pool_wallet/README.md`, `Session::sync`).
- To check what it read, it asks the pool for the oldest 64 waiting
  payments, the same set for every wallet, so the question does not point
  at its own ([`userland/capsule_shield/src/ops/pool_anchor.rs:39`](../../../userland/capsule_shield/src/ops/pool_anchor.rs#L39 "QUEUED")).
- A node is trusted to answer and for nothing else. The tree built from
  the logs is held to the root and count the pool keeps, on two hosts,
  and a log that does not read is refused before the core sees it
  ([`userland/capsule_shield/src/ops/pool_anchor.rs:71`](../../../userland/capsule_shield/src/ops/pool_anchor.rs#L71 "held"),
  `userland/shield_pool_chain/src/`).

## In short

The amount and the payee of a private send are meant to stay out of sight.
The account that pays in, the account that sends each spend and the
account a withdrawal pays are public. The wallet sends every private send
and insert from the account that paid in, so 0.9.4 offers no way to keep
those two apart; only a withdrawal of a staked pool goes through a
bundler instead.

## Not yet shown

- A deposit, a private send and a withdrawal on the depth 26 pool inside
  a booted guest, against a local fork of mainnet. A development image
  can now take them: its wallet names the pool on the local chain (`LOCAL`
  in [`userland/capsule_wallet_nonos/src/wallet/chain_nets.rs`](../../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs)), and
  [`tools/nonos_qemu/pool_fork.py`](../../../tools/nonos_qemu/pool_fork.py) checks a fork past the pool block and
  funds the account of the wallet on it. `tools/nonos_qemu/pool_run.sh`
  starts that fork, makes the same moves with the pool wallet on the host
  (`userland/shield_pool_wallet/tests/fork.rs`) and can keep it for a
  guest. Neither has been run for this release yet.
