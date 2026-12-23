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

//! A file changed in any way does not open: a byte flipped in every field,
//! cut at every length or padded, a cost outside the bounds refused before
//! any work; a wrong password; two saves that share nothing.

use alloc::vec::Vec;

use super::{file, salt, words, PASSWORD, TEST};
use crate::format::{Header, Refused, HEADER_LEN};
use crate::seal::{key, open_keyed};

/// Open with a count of Argon2 segments, to see whether work was done.
fn open_counting(f: &[u8]) -> (Result<usize, Refused>, u32) {
    let mut work = 0u32;
    let mut out = [0u8; 512];
    let r = crate::open(f, PASSWORD, &mut out, &mut || work += 1);
    (r, work)
}

#[test]
fn a_byte_flipped_anywhere_is_refused() {
    let good = file(1);
    let k = key(PASSWORD, &salt(1), TEST, &mut || {}).unwrap();
    for i in 0..good.len() {
        let mut f = good.clone();
        f[i] ^= 0x01;
        let refused = match Header::parse(&f) {
            Err(_) => true,
            /* Salt and fingerprint and day: derived afresh, as opening does. */
            Ok(_) if (11..51).contains(&i) => open_counting(&f).0 == Err(Refused::Locked),
            Ok(_) => open_keyed(&f, &k, &mut [0u8; 512]) == Err(Refused::Locked),
        };
        assert!(refused, "byte {i} flipped still opens");
    }
}

#[test]
fn a_file_cut_or_padded_is_refused_before_any_work() {
    let good = file(2);
    for n in 0..good.len() {
        let (r, work) = open_counting(&good[..n]);
        assert!(r.is_err() && work == 0, "cut at {n}");
    }
    let mut longer = good.clone();
    longer.push(0);
    assert_eq!(open_counting(&longer), (Err(Refused::Damaged), 0));
}

#[test]
fn a_cost_outside_the_bounds_is_refused_before_any_work() {
    let good = file(3);
    let set = |at: usize, bytes: &[u8]| {
        let mut f = good.clone();
        f[at..at + bytes.len()].copy_from_slice(bytes);
        f
    };
    for f in [
        set(5, &32_768u32.to_le_bytes()),
        set(5, &131_072u32.to_le_bytes()),
        set(5, &u32::MAX.to_le_bytes()),
        set(9, &[2]),
        set(9, &[17]),
        set(10, &[0]),
        set(10, &[5]),
        set(51, &513u16.to_le_bytes()),
    ] {
        assert_eq!(open_counting(&f), (Err(Refused::Damaged), 0));
    }
    assert_eq!(open_counting(&set(0, b"NBAX")), (Err(Refused::NotABackup), 0));
    /* Below 1 was never a version; the version 1 file of kat.rs is what
     * every later one must still open. */
    assert_eq!(open_counting(&set(4, &[0])), (Err(Refused::Damaged), 0));
    assert_eq!(open_counting(&set(4, &[2])), (Err(Refused::Version), 0));
}

#[test]
fn a_wrong_password_is_refused_and_leaves_nothing_behind() {
    let good = file(4);
    let mut out = [0x77u8; 512];
    let r = crate::open(&good, b"correct horse batterz", &mut out, &mut || {});
    assert_eq!(r, Err(Refused::Locked));
    assert!(out.iter().all(|b| *b == 0), "the buffer is wiped");
}

#[test]
fn two_saves_share_no_salt_key_or_ciphertext() {
    let (a, b) = (file(5), file(6));
    let (ka, kb) =
        (key(PASSWORD, &salt(5), TEST, &mut || {}), key(PASSWORD, &salt(6), TEST, &mut || {}));
    assert_ne!(a[11..43], b[11..43], "salt");
    assert_ne!(ka.unwrap(), kb.unwrap(), "key");
    let (ca, cb): (Vec<u8>, Vec<u8>) = (a[HEADER_LEN..].to_vec(), b[HEADER_LEN..].to_vec());
    let same = ca.iter().zip(&cb).filter(|(x, y)| x == y).count();
    assert!(same < ca.len() / 8, "{same} of {} bytes alike", ca.len());
    assert_eq!(words().len(), usize::from(u16::from_le_bytes([a[51], a[52]])));
}
