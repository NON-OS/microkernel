// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Publisher fee-pool pages on the actual wallet reader and protocol.

#[path = "../../capsule_wallet_nonos/src/wallet/publish/pool_page.rs"]
mod pool_page;
#[path = "../../capsule_wallet_nonos/src/wallet/publish/pool_words.rs"]
mod pool_words;

use nonos_nox_config::Contract;
use nonos_settle_proto::{read_reply, view, view_calldata, PoolSource};
use pool_page::PoolPage;
use pool_words::{address_word, word};

const ACCOUNT: [u8; 20] = [9; 20];

fn page(source: PoolSource) -> PoolPage {
    PoolPage::new(source, 31337, ACCOUNT).expect("nonzero account")
}

fn answer(page: &mut PoolPage, value: [u8; 32]) {
    page.accept(&read_reply(&[value]).expect("one ABI word"));
}

#[test]
fn lists_positive_work_and_creator_shares_on_past_epochs_only() {
    for (source, contract) in
        [(PoolSource::Settlement, Contract::Settlement), (PoolSource::Escrow, Contract::Escrow)]
    {
        let mut page = page(source);
        let epoch = page.next().expect("epoch read");
        let v = view(epoch.view).expect("known read");
        assert_eq!(v.contract, contract);
        assert_eq!(v.signature, "epoch_now()");
        assert!(epoch.args.is_empty());

        answer(&mut page, word(2));
        for (pool, epoch, share) in [(1, 1, 7), (2, 1, 0), (1, 0, 0), (2, 0, 1)] {
            let read = page.next().expect("share read");
            let v = view(read.view).expect("known read");
            assert_eq!(v.contract, contract);
            assert_eq!(v.signature, "pool_share(uint8,uint256,address)");
            assert_eq!(read.args, [word(pool), word(epoch), address_word(ACCOUNT)]);
            let data = view_calldata(v, &read.args).expect("valid ABI");
            assert_eq!(&data[..4], &[0x38, 0x24, 0x89, 0xf0]);
            answer(&mut page, word(share));
        }
        assert!(page.done() && page.next().is_none());
        assert_eq!(page.shares.len(), 2);
        assert_eq!(page.shares[0].epoch, 1);
        assert!(!page.shares[0].creator);
        assert_eq!(page.shares[1].epoch, 0);
        assert!(page.shares[1].creator);
        assert_eq!(page.shares[1].amount, word(1));
    }
}

#[test]
fn bounded_pages_cover_each_epoch_without_overlap() {
    let mut page = page(PoolSource::Settlement);
    answer(&mut page, word(9));
    assert_eq!((page.lower, page.upper), (1, Some(9)));
    for _ in 0..16 {
        assert!(page.next().is_some());
        answer(&mut page, word(1));
    }
    assert!(page.done());
    page.advance();
    assert_eq!((page.lower, page.upper), (0, Some(1)));
    assert!(page.shares.is_empty());
    assert_eq!(page.next().expect("epoch zero").args[1], word(0));
    answer(&mut page, word(0));
    answer(&mut page, word(0));
    assert!(page.done());
    page.advance();
    assert!(page.next().expect("refresh epoch").args.is_empty());
}

#[test]
fn a_malformed_reply_does_not_make_an_empty_page_or_skip_the_read() {
    let mut page = page(PoolSource::Escrow);
    let initial = page.next().expect("epoch read");
    answer(&mut page, [255; 32]);
    assert!(page.refused && page.next().is_none() && !page.done());
    page.advance();
    assert_eq!(page.next(), Some(initial));
    answer(&mut page, word(1));
    let share = page.next().expect("share read");
    page.accept(&[]);
    assert!(page.refused && !page.done());
    page.advance();
    assert_eq!(page.next(), Some(share));
    assert!(!page.matches(1, ACCOUNT));
    assert!(!page.matches(31337, [0; 20]));
    assert!(PoolPage::new(PoolSource::Escrow, 31337, [0; 20]).is_none());
}

#[test]
fn epoch_zero_sends_no_share_reads() {
    let mut page = page(PoolSource::Escrow);
    answer(&mut page, word(0));
    assert_eq!(page.upper, Some(0));
    assert!(page.done() && page.next().is_none());
    answer(&mut page, word(1));
    assert!(page.refused);
}
#[test]
fn an_unknown_network_has_no_fee_ledger_pin() {
    assert!(PoolSource::Settlement.pin(0).is_none());
    assert!(PoolSource::Escrow.pin(0).is_none());
}

#[cfg(feature = "dev-chain")]
#[test]
fn the_local_chain_reads_the_configured_runtime_for_each_ledger() {
    use nonos_nox_config::{deployed, DEVNET};
    for (source, contract) in
        [(PoolSource::Settlement, Contract::Settlement), (PoolSource::Escrow, Contract::Escrow)]
    {
        assert_eq!(source.pin(DEVNET), deployed(DEVNET, contract).ok());
        assert!(source.pin(DEVNET).is_some());
    }
}
