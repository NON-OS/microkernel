//! What confirming a held review will send, signed now and named by each transaction's own id. The
//! review stays held and nothing leaves: the shell writes the ids down first, and the confirm that
//! follows signs the same bytes again, since a signature here depends on nothing else.

use super::account_view::VALID_FOR;
use super::Wallet;
use crate::custody::Vault;
use crate::error::{CustodyError, NetError, WalletError};
use crate::evm::tx::Eip1559;
use crate::evm::EvmAccount;
use crate::net::asset::Coin;
use crate::net::pool::ACTIVE;
use crate::wallet::fresh::handed_index;
use crate::wallet::{deposit_of, number_at};
use k256::ecdsa::SigningKey;

/// What a transaction of a review does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReviewedAct {
    Approval,
    Deposit,
    Settle,
}

/// One transaction a confirm will send, and the base units of the coin it moves.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReviewedTx {
    pub hash: [u8; 32],
    pub tx: Eip1559,
    pub act: ReviewedAct,
    pub coin: Coin,
    pub amount: u128,
}

impl Wallet {
    /// The account that signs the review `id`, and its transactions in the order they go.
    pub fn signed_review(&self, id: u64) -> Result<([u8; 20], Vec<ReviewedTx>), WalletError> {
        let (from, txs) = self.held_review(id)?;
        let key = match self.with(|s| (s.evm().signing_key(), s.evm().address()))? {
            (key, own) if own == from => {
                key.ok_or(WalletError::Custody { source: CustodyError::Locked })?
            }
            _ => self.fresh_key(&from)?,
        };
        let signed = txs.into_iter().map(|tx| {
            let hash = tx.sign(&key)?.hash;
            let (act, coin, amount) = act_of(&tx);
            Some(ReviewedTx { hash, tx, act, coin, amount })
        });
        let signed: Option<Vec<ReviewedTx>> = signed.collect();
        Ok((from, signed.ok_or(WalletError::ReviewExpired)?))
    }

    /// The review `id` as it is held, left there for its confirm.
    fn held_review(&self, id: u64) -> Result<([u8; 20], Vec<Eip1559>), WalletError> {
        let batch = self.batch.lock().map_err(|_| NetError::Transport)?;
        if let Some(b) = batch.as_ref().filter(|b| b.id == id && b.made.elapsed() < VALID_FOR) {
            return Ok((b.from, b.steps.iter().map(|s| s.0.clone()).collect()));
        }
        let pending = self.pending.lock().map_err(|_| NetError::Transport)?;
        let held = pending.as_ref().filter(|p| p.id == id && p.made.elapsed() < VALID_FOR);
        held.map(|p| (p.from, vec![p.tx.clone()])).ok_or(WalletError::ReviewExpired)
    }

    /// The key of a fresh address this wallet handed out, derived for one confirm; the seed is
    /// dropped, zeroed, before this returns.
    pub(super) fn fresh_key(&self, from: &[u8; 20]) -> Result<SigningKey, WalletError> {
        let index = handed_index(&self.paths().account, from).ok_or(WalletError::ReviewExpired)?;
        let seed = Vault::at(self.paths().vault.clone()).load(self.guard())?;
        let account = EvmAccount::at(seed.bytes(), index).filter(|a| a.address() == *from);
        drop(seed);
        account.and_then(|a| a.signing_key()).ok_or(WalletError::ReviewExpired)
    }
}

/// What `tx` does, read from the call it makes.
fn act_of(tx: &Eip1559) -> (ReviewedAct, Coin, u128) {
    let nox = ACTIVE.asset(Coin::Nox).map(|a| a.id);
    match (deposit_of(&tx.data), tx.data.starts_with(&APPROVE)) {
        (Some((asset, amount)), _) if Some(asset) == nox => {
            (ReviewedAct::Deposit, Coin::Nox, amount)
        }
        (Some((_, amount)), _) => (ReviewedAct::Deposit, Coin::Eth, amount),
        (None, true) => (ReviewedAct::Approval, Coin::Nox, number_at(&tx.data, 36).unwrap_or(0)),
        _ => (ReviewedAct::Settle, Coin::Eth, tx.value),
    }
}

/// approve(address,uint256)
const APPROVE: [u8; 4] = [0x09, 0x5e, 0xa7, 0xb3];

#[cfg(test)]
#[path = "signed_review_test.rs"]
mod signed_review_test;
