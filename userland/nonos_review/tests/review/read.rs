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

//! A review signed here reads back as written, and its bytes are the ones
//! abi/review.md lays out.

use crate::support::{key, review, signed};
use nonos_review::{id, read, tag, HEAD_LEN, MAX_LEN, SIG_LEN};

#[test]
fn a_signed_review_reads_back_as_written() {
    let kp = key(1);
    assert_eq!(read(&signed(1)), Ok(review(&kp)));
}

#[test]
fn the_record_is_laid_out_as_the_abi_says() {
    let b = signed(1);
    let r = review(&key(1));
    assert_eq!(&b[..4], b"NRV1");
    assert_eq!(&b[4..8], &[1, 4, 0, 0]);
    assert_eq!(&b[8..40], &r.release);
    assert_eq!(&b[40..72], &r.receipt);
    assert_eq!(&b[72..80], &r.written_at.to_le_bytes());
    assert_eq!(&b[80..112], &r.key);
    assert_eq!(&b[112..114], &(r.listing.len() as u16).to_le_bytes());
    assert_eq!(&b[114..116], &(r.text.len() as u16).to_le_bytes());
    assert_eq!(&b[HEAD_LEN..HEAD_LEN + r.listing.len()], &r.listing[..]);
    assert_eq!(b.len(), HEAD_LEN + r.listing.len() + r.text.len() + SIG_LEN);
}

#[test]
fn the_largest_review_fits_the_bound() {
    let kp = key(2);
    let mut r = review(&kp);
    r.listing = vec![b'a'; 128];
    r.text = "w".repeat(1024);
    let b = nonos_review::sign(&r, &kp).expect("the largest review signs");
    assert_eq!(b.len(), MAX_LEN);
    assert_eq!(read(&b), Ok(r));
}

#[test]
fn signing_is_deterministic_and_the_id_is_its_blake3() {
    assert_eq!(signed(3), signed(3));
    assert_eq!(id(&signed(3)), *blake3::hash(&signed(3)).as_bytes());
    assert_ne!(id(&signed(3)), id(&signed(4)));
}

#[test]
fn the_tag_is_one_per_listing_and_receipt() {
    let t = tag(b"community.notes", &[9; 32]);
    assert_eq!(t, tag(b"community.notes", &[9; 32]), "any key, same tag");
    assert_ne!(t, tag(b"community.notes", &[8; 32]), "another receipt");
    assert_ne!(t, tag(b"community.note", &[9; 32]), "another listing");
    assert_ne!(tag(b"a", &[0; 32]), tag(b"", &[0; 32]), "lengths are bound");
}
