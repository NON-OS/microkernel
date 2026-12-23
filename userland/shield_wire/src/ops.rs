// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The operations.

/// The service name the shield registers and the wallet looks up.
pub const SERVICE: &[u8] = b"nonos.shield";

/// Whether a wallet is stored, unlocked, its nox1 address, balances, where
/// the store is kept (`kept`, memory or volume) and the job the worker is
/// running (`job`), and the history of the account from its store: `history=1`
/// then one `entry` value an entry, `kind|coin|amount|stage|tx|at`, oldest
/// first. Answered at once.
pub const OP_STATE: u16 = 1;
/// Open the shield from the recovery words of the wallet, or unlock the one
/// stored. Fields: the 0x account, then the words, space separated.
pub const OP_OPEN_WORDS: u16 = 2;
/// Open the shield from a private key, for a wallet imported from one.
/// Fields: the 0x account, then the key in hex.
pub const OP_OPEN_KEY: u16 = 3;
/// Read the whole history of the pool and find the notes of this wallet. A job.
pub const OP_SYNC: u16 = 4;
/// Review a deposit into the pool. Fields: coin (ETH or NOX), amount. A job.
pub const OP_REVIEW_SHIELD: u16 = 5;
/// Send the transaction a review holds. Fields: the review id. A job.
pub const OP_CONFIRM: u16 = 6;
/// The fee a spend pays now. Fields: coin, amount, withdraw (0 or 1). A job.
pub const OP_QUOTE: u16 = 7;
/// Prove and publish a private payment. Fields: coin, nox1 address,
/// amount, early (0 or 1). A job.
pub const OP_SEND: u16 = 8;
/// Prove and publish a withdrawal. Fields: coin, 0x address, amount,
/// early. A job.
pub const OP_WITHDRAW: u16 = 9;
/// Follow the last spend: landed, waiting, republished, or spent
/// elsewhere, and whether settling it yourself is offered. A job; in its
/// RESULT the state of the follow is `job_state` (`Values::put_job`). Each
/// spend kept before the last is one `earlier` value,
/// `id|state|minutes|self_settle|tx`, oldest first; one that landed is
/// reported once and then forgotten.
pub const OP_FOLLOW: u16 = 10;
/// Review settling the last spend from the public account, or with a
/// field, the earlier one kept under that id. A job.
pub const OP_REVIEW_SELF_SETTLE: u16 = 11;
/// Return to the balance every pending note the chain shows unspent. A job.
pub const OP_TAKE_BACK: u16 = 12;
/// The next unused 0x account of these words, for a withdrawal. Answered
/// at once from what was read after the last job.
pub const OP_FRESH_ADDRESS: u16 = 13;
/// Stop the proof in flight at its next phase.
pub const OP_CANCEL: u16 = 14;
/// What the last job answered, or that it is still running.
pub const OP_RESULT: u16 = 15;
/// Forget the open session and stop a proof in flight; the sealed store
/// stays. Answered at once, whatever the store is doing.
pub const OP_LOCK: u16 = 16;
/// The address of the shielded pool account at tree depth 26 the recovery
/// words open: account 0, as `address` (nox1 text) and `fingerprint`.
/// Fields: the words, space separated. Answered at once; nothing stored.
pub const OP_POOL_ADDRESS: u16 = 19;
/// Open the account of the recovery words on one deployment of the pool at
/// tree depth 26. Fields: the chain id, the 0x address of the pool, the
/// block it was deployed in, then the words, space separated. Answered at
/// once with `address` and `fingerprint`; the keys stay until LOCK, and
/// nothing is stored.
pub const OP_POOL_OPEN: u16 = 20;
/// Read the logs of that pool to the head of the chain and find the notes
/// of the account. A job; its RESULT holds `head`, `events` and the values
/// of POOL_STATE.
pub const OP_POOL_SYNC: u16 = 21;
/// What the open account of the depth 26 pool holds, as of the last sync:
/// `open` (0 or 1), then `chain`, `pool`, `address`, `read_to` (the next
/// block a sync reads, absent before the first), `transfers` and `waiting`
/// (the records settled and the payments not yet in the tree, of anyone),
/// `stake` (the wei locked for the pool at the ERC-4337 EntryPoint, absent
/// when it could not be asked: at 0 no bundler carries an operation, and a
/// withdrawal is sent by the account of the wallet),
/// and one `held` value an asset, `0x asset|spendable|pending|notes|unit`,
/// the sums in units of the pool and `unit` the base units of the asset in
/// one of them, empty when the pool could not be asked. ETH first.
/// Answered at once.
pub const OP_POOL_STATE: u16 = 22;
/// The calls of a public payment into a note of the open account. Fields:
/// the 0x asset (zero is ETH) and the units. A job; its RESULT holds
/// `unit` (base units of the asset in one unit of the pool), `cost` in
/// base units (the amount: the pool takes no fee), `cm` (the commitment the
/// Pay log of this payment carries), and one `call` value for each call
/// the account sends, in order: `0x to|wei|bytes`. A token has two, the
/// approval of exactly `cost` and then the payment.
pub const OP_POOL_DEPOSIT: u16 = 23;
/// Plan and prove a transfer of the open account. Fields, by the first:
/// `send`, asset, units, the nox1 receiver, the 0x sender of the
/// transaction; `insert`, asset, sender; `withdraw`, asset, units, the 0x
/// receiver, sender; `operation`, asset, units, receiver, sender, then the
/// fee cap and the tip cap in wei a gas: the withdrawal as an ERC-4337
/// operation that pays the sender back out of the note. A job; its RESULT
/// holds `kind`, `proof_bytes`, `relay` (units of the note set aside for
/// gas, 0 unless an operation) and the one `call` that settles it.
pub const OP_POOL_SPEND: u16 = 24;
/// One piece of the calldata of a call the last DEPOSIT or SPEND named.
/// Fields: the index of the call and the byte offset. Answered at once
/// with `data` (0x hex, at most 6,000 bytes) and `left`, the bytes after
/// this piece. The calls are forgotten at LOCK and at the next open.
pub const OP_POOL_CALL: u16 = 25;
/// What reached the open account of the depth 26 pool, as of the last sync:
/// `open` (0 or 1), then `read_to` (absent before the first), `older` (how
/// many before those listed are no longer kept) and one `got` value a note,
/// oldest first, at most 64: `0x asset|units|unit|block|way|leaf`, `way`
/// being `public` (paid to the pool in public) or `private`. Notes of this
/// account alone, without its change; no memo and no key. Read only,
/// answered at once.
pub const OP_POOL_RECEIVED: u16 = 26;
/// What the pool keeps for receivers that refused a payout. Fields: the 0x
/// assets, comma separated, then the 0x accounts of the wallet, the one on
/// show first. That account is asked for in each asset, another of the
/// wallet where the logs show a payout to it, and every receiver these
/// words withdrew to, each at two hosts. A job; its RESULT holds `asked`
/// (how many receivers and assets), one `owed` value for each that is kept
/// something, `0x receiver|0x asset|base units`, at most 64, and `more`,
/// how many beyond those. One that cannot be read ends the job.
pub const OP_POOL_OWED: u16 = 28;
/// The call that pays a receiver all the pool keeps for it, which anyone
/// may send and which pays that receiver alone. Fields: the 0x receiver and
/// the 0x asset. A job; its RESULT holds `amount` (base units kept now, at
/// two hosts) and the one `call`. Refused when nothing is kept.
pub const OP_POOL_CLAIM: u16 = 29;
