# shield_pool_wallet

The wallet of the depth 26 shielded pool (NON-OS/shielded-pool, core at
cbbec04daee65275134fdd8813657434346b0a62) as the shield capsule holds it.

- `Session::open(words, pool, deployed)`: the keys of the recovery words
  and an empty view of the pool, read from the block the pool was deployed
  in.
- `Session::sync(chain, seen)`: pages of 10,000 blocks, two `eth_getLogs`
  a page (`Pay`, then `Transfer`), each log read by `shield_pool_chain`.
  At the head the pool is asked for `count()` and `tail()`; a view that
  does not hold as many leaves and payments forgets everything and stops
  with `Stop::History`, so a node that hides a log cannot leave the wallet
  on a wrong tree.
- `Session::held()`: per asset, the spendable and pending units and the
  number of notes.
- `Session::deposit(...)`: the `approve` and `pay` calls of a public
  payment into the pool, with its cost: the amount, no fee.
- `Session::send`, `insert`, `withdraw`, `withdraw_by_operation`: the plan
  of a spend, proved by `prove`, and `settle(proved, sender)` the call that
  carries it. A spend of zero units is refused. The pool pays relay and tip
  only to the account that sends the settle, so `settle` refuses a spend
  that pays either to another payee.

- `Session::operation(proved, gas, beneficiary)`: a withdrawal built by
  `withdraw_by_operation` as the `handleOps` call of the EntryPoint. Its
  payee is `gas.payee()`, a hash of the EntryPoint and the gas fields of
  `Gas::withdrawal`, so the operation holds only with exactly that gas.
- `unit(chain, pool, asset)`: the base units in one unit of an asset; a
  token with no readable `decimals()` is refused, as the pool refuses it.
- `stake(chain, pool)`: the wei locked for the pool at the EntryPoint; at
  zero no bundler carries an operation and the wallet sends it itself.

No connection is opened here. The caller hands in `Chain`, the one way to
ask a node; a node is trusted for what it answers and for nothing else:
every proof and every record is checked by the pool on chain.

Tests: `cargo test --release` (`tests/sync.rs`, `refused.rs`, `deposit.rs`,
`spend.rs`), against a node made of the logs the core itself produces; one
test proves a whole transfer. `tests/fork.rs` makes every move on the
contract of mainnet itself, on a local fork: `tools/nonos_qemu/pool_run.sh`
starts the fork and runs it.
