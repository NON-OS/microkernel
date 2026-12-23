# capsule_shield: contract and wire

This page covers what the kernel grants the shield service, who may call it,
and the requests and answers of its wire.

## Microkernel contract

- Service `service:5012:nonos.shield`, reply
  `reply:5013:endpoint.nonos.shield.reply` (`Capsule.mk`). The kernel mirror
  `src/userspace/capsule_shield` embeds the signed bytes and init spawns it
  after the network, with exactly the bits below.
- `CAPSULE_REQUIRED_CAPS = 0x7d`: CoreExec, Network, IPC, Memory, Crypto and
  FileSystem.

  | Bit | Capability | Why |
  |---|---|---|
  | 0x01 | CoreExec | run at all, threads, `MkExit` |
  | 0x04 | Network | every read and send, through `net.socks5` (Nym) or `net.anon` (Tor) |
  | 0x08 | IPC | the wallet window calls, and the two network services |
  | 0x10 | Memory | the heap of the prover, about a gigabyte while it proves |
  | 0x20 | Crypto | `CryptoRandom` for blindings and proof entropy, `MachineKey` for the file of the store key |
  | 0x40 | FileSystem | the sealed note store under `/data/shield` |

- It is a std capsule (`CAPSULE_BUILD_STD = std,panic_abort`), so the prover
  runs its parallel phases on a rayon pool with one worker per online core
  (`userland/capsule_shield/src/pool.rs`).
- The feature `nonos-capsule-shield` is in `microkernel-desktop-base`, the set
  every online desktop carries. The airgapped profile takes it out with the
  other network programs (`tools/nix/config.nix`).

## Who may call it

Only the wallet window. The sender of every request is matched against the pids
registered as `app.nonos_wallet`, `app.nonos_wallet.1` and
`app.nonos_wallet.2`; anything else is answered `STATUS_DENIED` and nothing
runs (`userland/capsule_shield/src/service.rs`).

## Wire format

A request is a sequence number, an op and a body of newline-separated fields;
a reply is the sequence number, a status and a body of `key=value` lines
(`shield_wire`). Answers are immediate. Long work (open, sync, review,
confirm, quote, send, withdraw, follow, self-settle, take back) starts as one
background job and answers `STATUS_STARTED`; the window polls `OP_RESULT`
each tick and may `OP_CANCEL` a proof. A release answers the ops of the
older pool on Sepolia (1 to 13, 17, 18 and 27) with `STATUS_REFUSED`
(`userland/capsule_shield/src/dispatch.rs`). A second job while one runs is
answered `STATUS_BUSY` with the name of the running job (`userland/capsule_shield/src/jobs.rs`).

`OP_POOL_ADDRESS` (19) answers at once with the address of the shielded pool
account at tree depth 26 that the words open: account 0 of
`shielded-pool-core` (NON-OS/shielded-pool `cbbec04`), as `address` (nox1
text) and `fingerprint`. The words come in the request, are held in the same
zeroing wrapper as an open, and nothing is stored (`userland/capsule_shield/src/ops/pool_address.rs`).

`OP_POOL_OPEN` (20) opens the depth 26 pool for one sitting: the chain id
(1 or 11155111; in a `devnet` build also 31337, the local test chain, where
the pool is the mainnet pool on a fork past its block, `userland/capsule_shield/src/ops/pool_pin.rs`), the pool contract, the block it was deployed in and the
recovery words. The keys stay in the capsule (`shield_pool_wallet`) until
`OP_LOCK`. `OP_POOL_SYNC` (21) is a job: it reads the `Pay` and `Transfer`
logs of the pool to the head over Tor, each node of the list tried in turn
(`userland/capsule_shield/src/ops/pool_node.rs`), and answers the block read to, the transfers and
waiting payments seen, and one `held` line per asset
(`asset|spendable|pending|notes|unit`). `OP_POOL_STATE` (22) answers at once
with what the last open or sync left, or `open=0`. `OP_POOL_RECEIVED` (26)
answers the same way with the newest 64 notes that reached the account, a
`got` line each (`asset|units|unit|block|way|leaf`): its own notes only,
without its change, with no memo and no key.

A sync also asks the EntryPoint for the stake of the pool and the state
names it (`stake`, in wei). The pool works unstaked; only bundlers refuse
its operations, so at 0 the wallet offers the withdrawals its own account
sends.

`OP_POOL_DEPOSIT` (23) is a job that asks the pool for the unit of the
asset and answers the calls of a public payment into a note of the account:
for a token the approval of exactly the cost and then `pay`. The cost is
the amount: the pool takes no fee. `OP_POOL_SPEND` (24) is a job that plans a
private payment, an insert of pending notes or a withdrawal on the view,
proves it, and keeps the one call that settles it: `settle` on the pool
from the sender named, or, for an operation, `handleOps` on the ERC-4337
EntryPoint, which pays the sender back out of the note. The keys are held
only while the transfer is planned and its call written; a lock during the
proof ends the job with no call (`userland/capsule_shield/src/ops/pool_spend.rs`). `OP_POOL_CALL`
(25) hands the calldata of a kept call to the window in pieces of 6,000
bytes. The capsule signs and sends nothing on this path: the account of the
wallet sends the calls, and any account can.

The pool pays with a bounded call and keeps, in the name of the receiver,
what that receiver did not take. It logs nothing of it, so `OP_POOL_OWED`
(28), a job, asks the pool for `owed(receiver, asset)`: the account on show
in each asset named, another account of the wallet only where the logs show
a payout to it, and every receiver the open account withdrew to, which the
records it sealed bring back from the words alone. Each is asked of two
hosts; one figure that cannot be read, or on which they differ, ends the job,
so a list is never short without saying so. `OP_POOL_CLAIM` (29) asks for one
of them again and answers `amount` and the call `claim(receiver, asset)`,
which any account can send and which pays that receiver alone
(`userland/capsule_shield/src/ops/pool_owed.rs`).

| Status | Meaning |
|---|---|
| `0` OK | the answer is in the body |
| `1` STARTED | the job runs; ask `OP_RESULT` |
| `2` BUSY | another job runs |
| `3` REFUSED | `why=` says why, in a sentence the window shows |
| `-22` MALFORMED | the request did not parse, or the op is unknown |
| `-13` DENIED | the sender is not the wallet window |
