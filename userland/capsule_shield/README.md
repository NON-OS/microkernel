# capsule_shield

`nonos.shield`, the NOX Shield wallet the phone apps run, as the service the
NONOS wallet window calls. It holds one `Wallet` of the phones' core
([`userland/shield_core`](../shield_core/README.md)) and answers the window
over IPC: open the shield from the recovery words of the account, read the pool,
review and send deposits, prove private payments and withdrawals on this
machine, follow them to the chain and settle one from the public account
when no lander does. The side of the window is
[`capsule_wallet_nonos`](../capsule_wallet_nonos/README.md); the wire between
them is [`shield_wire`](../shield_wire).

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
  (`src/pool.rs`).
- The feature `nonos-capsule-shield` is in `microkernel-desktop-base`, the set
  every online desktop carries. The airgapped profile takes it out with the
  other network programs (`tools/nix/config.nix`).

## Who may call it

Only the wallet window. The sender of every request is matched against the pids
registered as `app.nonos_wallet`, `app.nonos_wallet.1` and
`app.nonos_wallet.2`; anything else is answered `STATUS_DENIED` and nothing
runs (`src/service.rs`).

## Wire format

A request is a sequence number, an op and a body of newline-separated fields;
a reply is the sequence number, a status and a body of `key=value` lines
(`shield_wire`). Answers are immediate. Long work (open, sync, review,
confirm, quote, send, withdraw, follow, self-settle, take back) starts as one
background job and answers `STATUS_STARTED`; the window polls `OP_RESULT`
each tick and may `OP_CANCEL` a proof. A second job while one runs is
answered `STATUS_BUSY` with the name of the running job (`src/jobs.rs`).

`OP_POOL_ADDRESS` (19) answers at once with the address of the shielded pool
account at tree depth 26 that the words open: account 0 of
`shielded-pool-core` (NON-OS/shielded-pool `cbbec04`), as `address` (nox1
text) and `fingerprint`. The words come in the request, are held in the same
zeroing wrapper as an open, and nothing is stored (`src/ops/pool_address.rs`).

`OP_POOL_OPEN` (20) opens the depth 26 pool for one sitting: the chain id
(1 or 11155111; in a `devnet` build also 31337, the local test chain, where
the pool is the mainnet pool on a fork past its block, `src/ops/pool_pin.rs`), the pool contract, the block it was deployed in and the
recovery words. The keys stay in the capsule (`shield_pool_wallet`) until
`OP_LOCK`. `OP_POOL_SYNC` (21) is a job: it reads the `Pay` and `Transfer`
logs of the pool to the head over Tor, each node of the list tried in turn
(`src/ops/pool_node.rs`), and answers the block read to, the transfers and
waiting payments seen, and one `held` line per asset
(`asset|spendable|pending|notes|unit`). `OP_POOL_STATE` (22) answers at once
with what the last open or sync left, or `open=0`.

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
proof ends the job with no call (`src/ops/pool_spend.rs`). `OP_POOL_CALL`
(25) hands the calldata of a kept call to the window in pieces of 6,000
bytes. The capsule signs and sends nothing on this path: the account of the
wallet sends the calls, and any account can.

| Status | Meaning |
|---|---|
| `0` OK | the answer is in the body |
| `1` STARTED | the job runs; ask `OP_RESULT` |
| `2` BUSY | another job runs |
| `3` REFUSED | `why=` says why, in a sentence the window shows |
| `-22` MALFORMED | the request did not parse, or the op is unknown |
| `-13` DENIED | the sender is not the wallet window |

## Keys and secrets

- The recovery words arrive once, from the keyring through the window, and
  are held in a wrapper that zeroes them when the job ends, whether it ran or
  was refused. The request buffer is zeroed after every reply.
- The file key of the store is sealed under a key derived from the machine root
  (`nonos_vault`, `src/guard.rs`), which the TPM gives only to this machine in
  the boot state that sealed it. A store opens only when its derived account
  is that of the window.
- Randomness is the CSPRNG of the kernel through the custom backend of the getrandom; a
  short draw is an error, never zeros (`src/random.rs`).

## Network

Every byte goes over the anonymity network the machine has chosen, Nym or
Tor, through `nonos_route_link` with TLS 1.3 from `nonos_tls`. Direct is
refused, never fallen back to. The one exception is a `devnet` build, a
development image alone: it dials the one RPC name of the local test chain
directly at the boot lane (`shield_core/src/net/tor/stream_open.rs`).
Landers are reached as their five Tor onion services (`<56 letters>.onion`, `shield_core/src/net/pools.rs`), the same list
the phones use, through `net.anon` whatever the default network; when none
lands a spend, the window offers Settle it myself, with the sentence on what
that links, after a refusal or 30 minutes.

## The prover

`nox_prover` from STARKs, unchanged, at the commit the flake pins. The
capsule ships the periodic cache the prover proves from, made and checked by
the Nix build (`src/periodic.rs`); without it a proof costs about a quarter
more time and half a gigabyte more memory.

## Verification

- `shield_core` tests and pinned production vectors
  (`cargo test --release` in `userland/shield_core`, and its README for the
  vectors).
- `shield_wire` tests, and `wallet_proofs` for the side of the window.
- `nix build .#capsule-shield` builds it hermetically.
- On a boot: `[SHIELD] capsule spawned` from init, and the window Shield
  screen opening (docs/TESTING-LOCALLY.md).
