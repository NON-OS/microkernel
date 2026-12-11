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

//! Reviews signed as a machine signs them.

use nonos_ed25519::KeyPair;
use nonos_review::{sign, Review};

use crate::reviews_book::Book;

pub const PACKAGE: [u8; 32] = [7; 32];

pub fn key(seed: u8) -> KeyPair {
    KeyPair::from_seed([seed; 32])
}

/// A review by key `seed` of `listing`, with receipt `receipt`, written at `at`.
pub fn signed(seed: u8, listing: &str, receipt: u8, at: u64) -> Vec<u8> {
    let kp = key(seed);
    let review = Review {
        stars: 5,
        release: PACKAGE,
        receipt: [receipt; 32],
        written_at: at,
        key: kp.public,
        listing: listing.as_bytes().to_vec(),
        text: "Works.".into(),
    };
    sign(&review, &kp).expect("a valid review signs")
}

/// A review by a key of its own for each `n`, to flood with.
pub fn by(n: usize, listing: &str) -> Vec<u8> {
    let seed = [n as u8, (n >> 8) as u8, 0xf1, 0];
    let kp = KeyPair::from_seed([seed; 8].concat().try_into().expect("32 bytes"));
    let review = Review {
        stars: 1,
        release: PACKAGE,
        receipt: [0; 32],
        written_at: 1 + n as u64,
        key: kp.public,
        listing: listing.as_bytes().to_vec(),
        text: String::new(),
    };
    sign(&review, &kp).expect("a valid review signs")
}

/// The first seed byte and time of each review of `listing`, as served.
pub fn texts(book: &Book, listing: &str) -> Vec<(u8, u64)> {
    let seed_of = |k: &[u8; 32]| (1..=9).find(|s| key(*s).public == *k).unwrap_or(0);
    book.of(listing.as_bytes())
        .iter()
        .map(|k| (seed_of(&k.review.key), k.review.written_at))
        .collect()
}

/// The market lists PACKAGE under every listing.
pub fn listed(_: &[u8], package: &[u8; 32]) -> bool {
    *package == PACKAGE
}
