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

//! Which 0x account sends a transaction. The Ethereum side sends from the
//! open account. The calls that settle on the pool, an insert, a private
//! payment and a withdrawal, are sent from the settle account, the Private
//! side's own 0x account: m/44'/60'/0'/0/1 of the words, with its own
//! nonce, ledger and ETH for the fee. A deposit is still sent from the open
//! account, since the pool takes a deposit from the account that sends it.
//! Pure.

/// The path of the settle account: index 1 on m/44'/60'/0'/0/i.
pub const SETTLE_INDEX: u8 = 1;
pub const SETTLE_BRANCHED: bool = false;

pub const NO_SETTLE_ACCOUNT: &str = "The Private side's own 0x account could not be opened \
    from the recovery words, so nothing was signed.";
pub const SETTLE_IS_OPEN: &str = "The open Ethereum account is the one the Private side sends \
    from. Open another account first.";

/// The account a transaction is sent from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sender {
    /// The account open on the Ethereum side.
    #[default]
    Open,
    /// The settle account, which sends the pool's settle calls.
    Settle,
}

/// A keyring account: its id and its address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signer {
    pub id: u32,
    pub address: [u8; 20],
}

/// Who sends a call of the pool: a deposit from the open account, every
/// other call from the settle account.
pub fn for_pool(deposit: bool) -> Sender {
    if deposit {
        Sender::Open
    } else {
        Sender::Settle
    }
}

/// Whether `(index, branched)` is the settle account's path.
pub fn is_settle_path(index: u8, branched: bool) -> bool {
    index == SETTLE_INDEX && branched == SETTLE_BRANCHED
}

/// The account that signs for `from`. The settle account must be derived and
/// must not be the open account, or the two sides would share one.
pub fn signer(from: Sender, open: Signer, pool: Option<Signer>) -> Result<Signer, &'static str> {
    match from {
        Sender::Open => Ok(open),
        Sender::Settle => {
            let pool = pool.ok_or(NO_SETTLE_ACCOUNT)?;
            if pool.address == open.address {
                return Err(SETTLE_IS_OPEN);
            }
            Ok(pool)
        }
    }
}

/// Whether a transaction sent from `address` is still this wallet's to
/// follow: sent from the open account or from the settle account.
pub fn ours(address: &[u8; 20], open: &[u8; 20], pool: Option<&[u8; 20]>) -> bool {
    address == open || pool == Some(address)
}

/// The account whose payments on their way are read next: the open one's
/// first, then the settle account's, so neither waits on the other's.
pub fn follow_next<'a>(
    open: &'a [u8; 20],
    open_waiting: bool,
    pool: Option<(&'a [u8; 20], bool)>,
) -> Option<&'a [u8; 20]> {
    match pool {
        _ if open_waiting => Some(open),
        Some((address, true)) => Some(address),
        _ => None,
    }
}

/// What a review read of the account that sends: its address, its nonce
/// counting what the node holds waiting, and the ETH it may still spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Own {
    pub address: [u8; 20],
    pub pending: u64,
    pub eth: Option<u128>,
}

/// The ETH that may still be spent: the balance read, less what its
/// transactions still waiting for a block may take. None while unread.
pub fn spendable(read: Option<u128>, waiting: u128) -> Option<u128> {
    read.map(|r| r.saturating_sub(waiting))
}
