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

//! What a card says of the reviews the market serves: each record read and
//! checked again, one forged or of another app neither counted nor shown,
//! the average in tenths, the newest three, and a review of another release
//! marked so. The words say the reviews were not checked on this machine.

use nonos_ed25519::KeyPair;
use nonos_review::{sign, Review};

use crate::store::reviews::{headline, said_line, summed, Said, SHOWN, SIGNED};

const SHOWN_PKG: [u8; 32] = [7; 32];

fn review(seed: u8, listing: &str, stars: u8, release: [u8; 32], text: &str) -> Vec<u8> {
    let kp = KeyPair::from_seed([seed; 32]);
    let r = Review {
        stars,
        release,
        receipt: [seed; 32],
        written_at: 100,
        key: kp.public,
        listing: listing.as_bytes().to_vec(),
        text: text.into(),
    };
    sign(&r, &kp).expect("signs")
}

#[test]
fn only_checked_reviews_of_this_app_are_counted() {
    let a = review(1, "community.notes", 5, SHOWN_PKG, "Fast.\nLocal.");
    let b = review(2, "community.notes", 4, [8; 32], "Older one.");
    let c = review(3, "community.notes", 4, SHOWN_PKG, "Fine.");
    let other = review(4, "community.other", 1, SHOWN_PKG, "Not this app.");
    let mut forged = review(5, "community.notes", 1, SHOWN_PKG, "Bent.");
    forged[30] ^= 1;
    let all: Vec<&[u8]> = vec![&a, &forged, &b, &other, &c];
    let got = summed(&all, 0, b"community.notes", Some(SHOWN_PKG));
    assert_eq!((got.count, got.tenths), (3, 43), "13 stars from 3 is 4.3");
    let said = |stars, text: &str, other_release| Said {
        stars,
        text: text.as_bytes().to_vec(),
        other_release,
        here: false,
    };
    assert_eq!(
        got.newest,
        vec![said(5, "Fast. Local.", false), said(4, "Older one.", true), said(4, "Fine.", false)]
    );
    let unknown = summed(&all, 0, b"community.notes", None).newest;
    assert!(unknown.iter().all(|s| s.other_release), "no release known, none claimed");
}

#[test]
fn the_card_shows_the_newest_few_in_the_order_served() {
    let texts = ["nine", "eight", "seven", "six", "five", "four", "three", "two", "one"];
    let many: Vec<Vec<u8>> = texts
        .iter()
        .enumerate()
        .map(|(i, t)| review(i as u8 + 1, "community.notes", 3, SHOWN_PKG, t))
        .collect();
    let refs: Vec<&[u8]> = many.iter().map(|r| &r[..]).collect();
    let got = summed(&refs, 0, b"community.notes", Some(SHOWN_PKG));
    assert_eq!(got.count, 9);
    let shown: Vec<&[u8]> = got.newest.iter().map(|s| &s.text[..]).collect();
    assert_eq!(shown, vec![&b"nine"[..], b"eight", b"seven"], "the first served are the newest");
    assert_eq!(SHOWN, 3);
}

#[test]
fn a_release_named_by_its_chunk_root_alone_has_no_review_of_its_own() {
    let a = review(1, "community.notes", 5, SHOWN_PKG, "Fine.");
    let got = summed(&[&a], 0, b"community.notes", Some([0; 32]));
    assert!(got.newest[0].other_release, "a package hash of zero is no release a review names");
}

#[test]
fn the_words_of_the_card() {
    let none = summed(&[], 0, b"community.notes", None);
    assert!(headline(&none).starts_with(b"No reviews yet"));
    let one = review(1, "community.notes", 1, SHOWN_PKG, "Slow.");
    let got = summed(&[&one], 0, b"community.notes", Some(SHOWN_PKG));
    assert_eq!(headline(&got), b"1.0 of 5 stars from 1 review".to_vec());
    let two = review(2, "community.notes", 2, SHOWN_PKG, "Meh.");
    let got = summed(&[&one, &two], 0, b"community.notes", Some([9; 32]));
    assert_eq!(headline(&got), b"1.5 of 5 stars from 2 reviews".to_vec());
    assert_eq!(said_line(&got.newest[0]), b"1 star (not the release shown): Slow.".to_vec());
    let five = Said { stars: 5, text: b"Works.".to_vec(), other_release: false, here: false };
    assert_eq!(said_line(&five), b"5 stars: Works.".to_vec());
    assert!(SIGNED.contains("not checked on this machine"));
    assert!(SIGNED.contains("not anonymous"));
}

#[test]
fn the_review_written_here_comes_first_and_says_so() {
    let mine = review(1, "community.notes", 5, SHOWN_PKG, "Mine.");
    let theirs = review(2, "community.notes", 3, SHOWN_PKG, "Theirs.");
    let got = summed(&[&mine, &theirs], 1, b"community.notes", Some(SHOWN_PKG));
    assert_eq!((got.count, got.others, got.tenths), (2, 1, 40));
    assert_eq!(said_line(&got.newest[0]), b"5 stars (written here): Mine.".to_vec());
    assert_eq!(said_line(&got.newest[1]), b"3 stars: Theirs.".to_vec());
    let alone = summed(&[&mine], 1, b"community.notes", Some(SHOWN_PKG));
    assert_eq!(alone.others, 0, "no review from another machine: no words on them");
}
