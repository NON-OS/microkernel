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

use super::rule::host::{host_byte, normal_host, MAX_HOST, MAX_LABEL};
use super::rule::record::{
    cred_granted, grant_cred, grant_for, pause, resume, revoke, Record, Refusal, MAX_CREDS,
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
    // The longest name: labels of 63, 63, 63 and 61 bytes and three dots.
    let longest = [vec![b'a'; 63], vec![b'a'; 63], vec![b'a'; 63], vec![b'a'; 61]].join(&b'.');
    assert_eq!(longest.len(), MAX_HOST);
    assert_eq!(norm(&longest).map(|v| v.len()), Some(MAX_HOST));
    let mut over = longest.clone();
    over.push(b'a');
    assert_eq!(norm(&over), None);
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

#[test]
fn every_label_is_non_empty_short_and_never_starts_or_ends_with_a_hyphen() {
    for bad in [
        &b"github.com."[..],
        b".github.com",
        b"a..b",
        b".",
        b"-a.com",
        b"a-.com",
        b"a.-b.com",
        b"a.com-",
        b"-",
    ] {
        assert_eq!(norm(bad), None, "{:?}", core::str::from_utf8(bad));
    }
    for good in [&b"a"[..], b"a-b.c", b"xn--bcher-kva.example", b"1.2.3.4", b"a.b.c"] {
        assert!(norm(good).is_some(), "{:?}", core::str::from_utf8(good));
    }
    let long = [b'a'; MAX_LABEL];
    assert!(norm(&long).is_some());
    let mut too_long = vec![b'a'; MAX_LABEL + 1];
    assert_eq!(norm(&too_long), None);
    too_long.insert(MAX_LABEL, b'.');
    assert!(norm(&too_long).is_some(), "two labels of 63 and 1");
}

/// The keyring's own rule (nonos_gitcred field::host), restated: whatever it
/// accepts, the kernel accepts as the same bytes, so a grant can be made for
/// every host an entry can hold and for no other.
fn keyring_accepts(h: &[u8]) -> bool {
    !h.is_empty()
        && h.len() <= 253
        && h.split(|&b| b == b'.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.iter().all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                && label[0] != b'-'
                && label[label.len() - 1] != b'-'
        })
}

#[test]
fn the_kernel_and_the_keyring_accept_the_same_lowercase_hosts() {
    let alphabet = b"a0-.";
    let mut checked = 0;
    for len in 1..=6usize {
        let mut word = vec![0usize; len];
        loop {
            let h: Vec<u8> = word.iter().map(|&i| alphabet[i]).collect();
            assert_eq!(norm(&h).as_deref() == Some(&h[..]), keyring_accepts(&h), "{h:?}");
            checked += 1;
            let mut i = 0;
            while i < len {
                word[i] += 1;
                if word[i] < alphabet.len() {
                    break;
                }
                word[i] = 0;
                i += 1;
            }
            if i == len {
                break;
            }
        }
    }
    assert_eq!(checked, 4 + 16 + 64 + 256 + 1024 + 4096);
}

#[test]
fn asking_about_no_host_is_never_a_grant() {
    let r = grant_cred(Record::with_identity([5; 16]), hash(1)).unwrap();
    assert!(grant_for(&r, Some(&hash(1))));
    assert!(!grant_for(&r, None));
    assert!(!grant_for(&pause(r), Some(&hash(1))));
    assert!(!grant_for(&revoke(r), Some(&hash(1))));
}

/// MkWorkbenchOf's table row asks only for a valid token, so its authority is
/// the handler's own check, and that check is the boundary an identity rests
/// on. Pinned in the source: the handler's first statement refuses anyone not
/// owning `keyring`, and nothing reads the pid, the host or the out pointer
/// before it; `keyring` is reserved and baked to the vendor's keyring alone.
#[test]
fn mk_workbench_of_refuses_everyone_but_the_keyring_before_reading_anything() {
    let src = include_str!("../../../../src/syscall/microkernel/workbench_of.rs");
    let head =
        "pub fn sys_workbench_of(pid: u64, host_ptr: u64, host_len: u64, out_ptr: u64) -> i64 {";
    let at = src.find(head).expect("the handler's signature moved");
    let body = &src[at + head.len()..];
    let lines: Vec<&str> = body.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    assert_eq!(
        lines[..3],
        ["if !crate::services::registry::caller_owns(\"keyring\") {", "return ERRNO_PERM;", "}",],
        "the keyring check is no longer the handler's first statement"
    );
    let gate = body.find("caller_owns(\"keyring\")").unwrap();
    for read in ["pid", "host_ptr", "host_len", "out_ptr", "usercopy", "host_hash", "standing("] {
        let first = body.find(read).unwrap_or(usize::MAX);
        assert!(first > gate, "{read} is used before the keyring check");
    }

    let reserved = include_str!("../../../../src/services/registry/reserved.rs");
    let names = reserved.split("const RESERVED_NAMES").nth(1).unwrap().split("];").next().unwrap();
    assert!(names.contains("\"keyring\""), "keyring left RESERVED_NAMES");
    let baked = include_str!(
        "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs"
    );
    assert_eq!(
        baked.matches("(\"keyring\",").count(),
        1,
        "keyring is baked to more than one capsule"
    );
    assert!(baked.contains("(\"keyring\", \"systems.nonos.keyring\")"));
}
