// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A machine as the Agora rows see it: its review key, the reviews written
//! on it and those it read from others as the market keeps them, and its
//! City. Between two machines only encoded frames pass, as net.nym carries
//! them, and each path is the one the services take: OP_SHARE_REVIEWS pages
//! to the City, `Agora::share` to the mixnet, `on_message` back, then
//! OP_PUT_REVIEW into the book, and OP_GET_REVIEWS to the window.

use city_agora::{Address, Agora, Own};
use nonos_ed25519::KeyPair;
use nonos_market_proto::{parse_reviews_answer, parse_share_answer, reviews_answer, share_answer};

use super::fixture::{listed, PACKAGE};
use super::share_page::page;
use crate::reviews_book::{Book, NotPut};
use crate::reviews_mine::{Mine, NotMine, Writer};
use crate::reviews_writer::{receipt_key, written};

/// The room of one answer of the market (REPLY_MAX in capsule_city).
const ROOM: usize = 64 * 1024;

pub struct Machine {
    pub kp: KeyPair,
    pub mine: Mine,
    pub book: Book,
    pub city: Agora,
    pub address: Address,
    /// What the market said to each review a peer sent.
    pub put: Vec<Result<(), NotPut>>,
}

pub fn address(n: u8) -> Address {
    Address { identity: [n; 32], encryption: [n ^ 0x55; 32], gateway: [n ^ 0xaa; 32] }
}

impl Machine {
    pub fn new(seed: u8, name: &str) -> Machine {
        let kp = KeyPair::from_seed([seed; 32]);
        let mut mine = Mine::default();
        mine.set_writer(Writer { key: kp.public, receipts: receipt_key(&kp.private) });
        let mut city = Agora::new(name);
        let address = address(seed);
        city.me = Some(address);
        Machine { kp, mine, book: Book::default(), city, address, put: Vec::new() }
    }

    /// The person writes a review of `listing` here, as OP_WRITE_REVIEW does.
    pub fn write(&mut self, listing: &str, stars: u8, text: &str, at: u64) -> Vec<u8> {
        let record = written(&self.kp, (listing.as_bytes(), PACKAGE), stars, text.as_bytes(), at);
        let record = record.expect("a review the person may write");
        assert_eq!(self.mine.put(&record), Ok::<(), NotMine>(()));
        record
    }

    /// The reviews written here as the City reads them, a page at a time.
    pub fn shared(&self) -> Vec<Vec<u8>> {
        let records = crate::reviews_pool::Pool::records(&self.mine);
        let mut out = Vec::new();
        while out.len() < records.len() {
            let shown = page(&records, out.len(), ROOM);
            let body = share_answer(records.len(), &shown).expect("a page fits");
            let (_, read) = parse_share_answer(&body).expect("the City reads it");
            assert!(!read.is_empty(), "a page with nothing on it");
            out.extend(read.into_iter().map(<[u8]>::to_vec));
        }
        out
    }

    /// The frames the City sends at `now`, encoded, each with its peer.
    pub fn send(&mut self, now: u64) -> Vec<([u8; 32], Vec<u8>)> {
        let mine = self.shared();
        let sends = self.city.share(&mine, now);
        sends.into_iter().map(|(to, f)| (to.peer(), f.encode().expect("fits"))).collect()
    }

    /// One message net.nym delivered: each review in it goes to the market.
    pub fn deliver(&mut self, bytes: &[u8], now: u64) {
        let own = Own { log_id: [0; 16], log: &[], records: 0 };
        for record in self.city.on_message(bytes, &own, now).reviews {
            let kept = self.book.put(&record, listed);
            self.put.push(kept);
        }
    }

    /// The reviews of `listing` the window is shown: the count written
    /// here, then each record, as OP_GET_REVIEWS answers.
    pub fn shown(&self, listing: &str) -> (usize, Vec<Vec<u8>>) {
        let mine: Vec<&[u8]> =
            self.mine.of(listing.as_bytes()).map(|k| &k.bytes[..]).into_iter().collect();
        let others: Vec<&[u8]> =
            self.book.of(listing.as_bytes()).iter().map(|k| &k.bytes[..]).collect();
        let body = reviews_answer(&mine, &others).expect("an answer fits");
        let (n, all) = parse_reviews_answer(&body).expect("the window reads it");
        (n, all.into_iter().map(<[u8]>::to_vec).collect())
    }
}

/// The person on each machine pastes the address of the other, and each
/// City greets: after this each knows the other as a peer.
pub fn meet(a: &mut Machine, b: &mut Machine, now: u64) {
    a.city.meet(b.address, now);
    for (to, f) in a.city.hello([1; 16], 0) {
        assert_eq!(to, b.address);
        b.deliver(&f.encode().expect("fits"), now);
    }
    assert!(b.city.peers.iter().any(|p| p.address == a.address), "greeted");
}
