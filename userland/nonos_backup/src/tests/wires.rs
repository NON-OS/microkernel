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

//! The ops read back as written, and refused when cut, empty or too long.

use alloc::vec::Vec;

use crate::format::Refused;
use crate::job::{Done, Offer};
use crate::wire::*;

#[test]
fn requests_read_back_as_written_and_are_refused_out_of_bounds() {
    let s = Seal { pid: 7, wallet: 9, fingerprint: [1, 2, 3, 4], password: b"twelve chars" };
    let p = seal_request(&s);
    let r = parse_seal(&p).unwrap();
    assert_eq!(
        (r.pid, r.wallet, r.fingerprint, r.password),
        (7, 9, [1, 2, 3, 4], &b"twelve chars"[..])
    );
    assert!(parse_seal(&p[..12]).is_none(), "no password");
    let long = [&p[..12], &[b'a'; MAX_PASSWORD + 1][..]].concat();
    assert!(parse_seal(&long).is_none(), "too long a password");
    let file = super::file(20);
    let c = Check { pid: 7, wallet: 9, password: b"twelve chars", file: &file };
    let p = check_request(&c);
    let r = parse_check(&p).unwrap();
    assert_eq!((r.pid, r.wallet, r.password, r.file), (7, 9, &b"twelve chars"[..], &file[..]));
    assert!(parse_check(&p[..22]).is_none(), "no file");
    assert!(parse_check(&p[..9]).is_none(), "cut");
    let huge = [&p[..], &[0u8; MAX_FILE][..]].concat();
    assert!(parse_check(&huge).is_none(), "too long a file");
}

#[test]
fn a_restore_is_asked_whole_and_its_answer_said_once() {
    let file = super::file(21);
    let p = open_request(7, b"twelve chars", &file);
    assert_eq!(parse_open(&p), Some((7, &b"twelve chars"[..], &file[..])));
    assert!(parse_open(&p[..18]).is_none(), "no file");
    assert!(parse_open(&open_request(7, b"", &file)).is_none(), "no password");
    assert!(parse_open(&[&p[..], &[0; MAX_FILE][..]].concat()).is_none(), "too long a file");
    for life in [None, Some((3, 9))] {
        assert_eq!(parse_take(&take_request(7, life)), Some((7, life)));
    }
    let yes = take_request(7, Some((3, 9)));
    for n in 0..yes.len() {
        assert!(parse_take(&yes[..n]).is_none(), "cut at {n}");
    }
    assert!(parse_take(&[&yes[..4], &[2][..], &yes[5..]].concat()).is_none(), "neither yes nor no");
}

#[test]
fn every_answer_reads_back_and_a_wrong_one_does_not() {
    let all = [
        Done::File(alloc::vec![1, 2, 3]),
        Done::Same,
        Done::Other,
        Done::Refused(Refused::NotABackup),
        Done::Refused(Refused::Version),
        Done::Refused(Refused::Damaged),
        Done::Refused(Refused::Locked),
        Done::Failed,
    ];
    for d in all {
        assert_eq!(read_answer(&answer(&d)), Some(d));
    }
    let offer = Done::Offer(Offer { address: [0xab; 20], day: super::DAY, tagged: true });
    assert_eq!(read_answer(&answer(&offer)), Some(offer));
    /* The words themselves are never on the wire. */
    let words = Done::Words(crate::phrase::Phrase::read(&super::words()).unwrap(), super::DAY);
    assert_eq!(answer(&words), answer(&Done::Failed));
    for bad in [&[][..], &[0], &[1, 0], &[8], &[6, 6], &[8; 25], &[8; 27]] {
        assert_eq!(read_answer(bad), None, "{bad:?}");
    }
    let _: Vec<u8> = answer(&Done::Same);
}
