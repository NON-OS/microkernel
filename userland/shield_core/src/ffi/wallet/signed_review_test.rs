use super::super::ticket::approve_calldata;
use super::super::{Pending, PendingBatch, Wallet};
use super::*;
use crate::custody::HardwareGuard;
use crate::evm::Network;
use crate::notes::NotePlaintext;
use crate::wallet::absorb_calldata;
use crate::wallet::fresh::keep_handed;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Open;

impl HardwareGuard for Open {
    fn wrap(&self, key: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        Ok(key)
    }

    fn unwrap_key(&self, blob: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        Ok(blob)
    }
}

/// A made wallet in a directory of its own.
fn wallet(name: &str) -> Arc<Wallet> {
    let dir = std::env::temp_dir().join(format!("nox-signed-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a directory");
    let w = Wallet::new(dir.to_string_lossy().into_owned(), Arc::new(Open)).expect("a wallet");
    w.create().expect("made");
    w
}

fn tx(nonce: u64, value: u128, data: Vec<u8>) -> Eip1559 {
    let (max_fee, max_priority_fee) = (20, 1);
    Eip1559 {
        chain_id: 11_155_111,
        nonce,
        max_priority_fee,
        max_fee,
        gas: 100,
        to: [9; 20],
        value,
        data,
    }
}

fn hold(w: &Wallet, id: u64, from: [u8; 20], tx: Eip1559, made: Instant) {
    let held = Pending { id, network: Network::Sepolia, from, tx, made, note: None };
    *w.pending.lock().expect("the slot") = Some(held);
}

#[test]
fn a_review_is_named_as_its_confirm_sends_it_and_stays_held() {
    let w = wallet("own");
    let (key, own) = w.with(|s| (s.evm().signing_key(), s.evm().address())).expect("open");
    let nox = ACTIVE.asset(Coin::Nox).expect("listed").id;
    let approve = approve_calldata(77).expect("a call");
    for (data, value, act, coin, amount) in [
        (approve, 0, ReviewedAct::Approval, Coin::Nox, 77),
        (absorb_calldata(nox, 78, &[1; 32]), 0, ReviewedAct::Deposit, Coin::Nox, 78),
        (absorb_calldata(0, 79, &[1; 32]), 79, ReviewedAct::Deposit, Coin::Eth, 79),
        (vec![1, 2, 3, 4], 0, ReviewedAct::Settle, Coin::Eth, 0),
    ] {
        let tx = tx(3, value, data);
        hold(&w, 5, own, tx.clone(), Instant::now());
        let hash = tx.sign(key.as_ref().expect("a key")).expect("signed").hash;
        let want = (own, vec![ReviewedTx { hash, tx, act, coin, amount }]);
        assert_eq!(w.signed_review(5), Ok(want.clone()));
        assert_eq!(w.signed_review(5), Ok(want), "still held, and the same again");
        assert_eq!(w.signed_review(6), Err(WalletError::ReviewExpired));
    }
}

#[test]
fn the_deposits_of_a_fresh_address_are_signed_by_its_own_key_in_order() {
    let w = wallet("fresh");
    let (index, from) = w.fresh_batch(9).expect("derived")[0];
    let step = |n| (tx(n, 5, absorb_calldata(0, 5, &[n as u8; 32])), note());
    let held =
        PendingBatch { id: 8, from, steps: vec![step(4), step(5), step(6)], made: Instant::now() };
    *w.batch.lock().expect("the slot") = Some(held);
    assert_eq!(w.signed_review(8), Err(WalletError::ReviewExpired), "never handed out");
    keep_handed(&w.paths().account, index, &from).expect("kept");
    let (by, txs) = w.signed_review(8).expect("signed");
    assert_eq!((by, txs.iter().map(|t| t.tx.nonce).collect::<Vec<_>>()), (from, vec![4, 5, 6]));
    let key = w.fresh_key(&from).expect("a key");
    for t in &txs {
        assert_eq!(t.hash, t.tx.sign(&key).expect("signed").hash);
    }
    assert!(w.batch.lock().expect("the slot").is_some(), "left for its confirm");
}

#[test]
fn a_review_past_its_time_is_not_named() {
    let w = wallet("late");
    let own = w.with(|s| s.evm().address()).expect("open");
    let Some(made) = Instant::now().checked_sub(VALID_FOR + Duration::from_secs(1)) else { return };
    hold(&w, 5, own, tx(1, 0, vec![]), made);
    assert_eq!(w.signed_review(5), Err(WalletError::ReviewExpired));
    /* Nor are the deposits of a fresh address, or those of another review. */
    let (index, from) = w.fresh_batch(9).expect("derived")[0];
    keep_handed(&w.paths().account, index, &from).expect("kept");
    let hold = |id, made| {
        let held = PendingBatch { id, from, steps: vec![(tx(1, 5, vec![]), note())], made };
        *w.batch.lock().expect("the slot") = Some(held);
    };
    hold(8, made);
    assert_eq!(w.signed_review(8), Err(WalletError::ReviewExpired));
    hold(8, Instant::now());
    assert_eq!(w.signed_review(7), Err(WalletError::ReviewExpired));
    assert!(w.signed_review(8).is_ok());
}

fn note() -> NotePlaintext {
    NotePlaintext { value: 1, asset_id: 0, blinding: Default::default(), spend_pk: [1; 4] }
}
