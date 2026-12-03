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

//! A workbench's identity and forge credential grants, and the one host
//! spelling a grant is made and asked under.

use super::rule::host::{host_byte, normal_host, MAX_HOST};
use super::rule::record::{
    cred_granted, grant_cred, pause, resume, revoke, Record, Refusal, MAX_CREDS,
};

fn norm(raw: &[u8]) -> Option<Vec<u8>> {
    let mut out = [0u8; MAX_HOST];
    normal_host(raw, &mut out).map(|n| out[..n].to_vec())
}

fn hash(n: u8) -> [u8; 32] {
    [n; 32]
}

#[test]
fn a_host_is_lowercased_and_otherwise_kept() {
    assert_eq!(norm(b"GitHub.COM"), Some(b"github.com".to_vec()));
    assert_eq!(norm(b"codeberg.org"), Some(b"codeberg.org".to_vec()));
    assert_eq!(norm(b"git-1.example.net"), Some(b"git-1.example.net".to_vec()));
}

#[test]
fn nothing_but_a_dns_name_is_a_host() {
    for bad in [
        &b""[..],
        b"example.com:443",
        b"example.com/repo",
        b"user@example.com",
        b"exa mple.com",
        b"example.com\0evil",
        b"\xc3\xa9xample.com",
        b"example_com",
    ] {
        assert_eq!(norm(bad), None, "{bad:?}");
    }
    assert_eq!(norm(&[b'a'; MAX_HOST]).map(|v| v.len()), Some(MAX_HOST));
    assert_eq!(norm(&[b'a'; MAX_HOST + 1]), None);
}

#[test]
fn every_byte_a_host_can_hold_is_a_lowercase_letter_digit_dash_or_dot() {
    for b in 0..=255u8 {
        match host_byte(b) {
            Some(c) => assert!(
                c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'.',
                "{b:#x}"
            ),
            None => assert!(!(b.is_ascii_alphanumeric() || b == b'-' || b == b'.'), "{b:#x}"),
        }
    }
}

#[test]
fn a_fresh_record_grants_nothing_and_keeps_its_identity() {
    let r = Record::with_identity([7; 16]);
    assert_eq!(r.identity, [7; 16]);
    assert_eq!(r.cred_count, 0);
    assert!(!cred_granted(&r, &hash(1)));
    assert_eq!(Record::fresh().identity, [0; 16]);
}

#[test]
fn a_grant_lists_its_host_once_and_stops_when_full() {
    let mut r = Record::with_identity([1; 16]);
    r = grant_cred(r, hash(1)).unwrap();
    assert!(cred_granted(&r, &hash(1)));
    assert!(!cred_granted(&r, &hash(2)));
    r = grant_cred(r, hash(1)).unwrap();
    assert_eq!(r.cred_count, 1);
    for n in 2..=MAX_CREDS as u8 {
        r = grant_cred(r, hash(n)).unwrap();
    }
    assert_eq!(r.cred_count, MAX_CREDS);
    assert_eq!(grant_cred(r, hash(99)), Err(Refusal::Full));
    assert_eq!(grant_cred(r, hash(1)).map(|x| x.cred_count), Ok(MAX_CREDS));
}

#[test]
fn revoke_takes_every_credential_grant_and_keeps_the_identity() {
    let r = grant_cred(Record::with_identity([9; 16]), hash(1)).unwrap();
    let dead = revoke(r);
    assert!(!cred_granted(&dead, &hash(1)));
    assert_eq!(dead.identity, [9; 16]);
    assert_eq!(grant_cred(dead, hash(1)), Err(Refusal::Revoked));
}

#[test]
fn pause_and_resume_keep_the_credential_grants() {
    let r = grant_cred(Record::with_identity([3; 16]), hash(4)).unwrap();
    let back = resume(pause(r)).unwrap();
    assert!(cred_granted(&back, &hash(4)));
    assert_eq!(back.identity, [3; 16]);
}
