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
//! Every rule of the credential table, at its edges.

use nonos_gitcred::field::{self, FieldError, HOST_MAX, PATH_MAX, PREFIX_MAX, TOKEN_MAX, USER_MAX};
use nonos_gitcred::index::Index;
use nonos_gitcred::wire::{self, Frame};
use nonos_gitcred::{plain, Asker, Entry, Refusal, Table, SLOTS};

fn entry(host: &str, prefix: &str, expiry: u32) -> Entry {
    Entry {
        generation: 0,
        enrolled_day: 0,
        expiry_day: expiry,
        host: host.into(),
        prefix: prefix.into(),
        user: b"ada".to_vec(),
        token: b"github_pat_TESTTOKENNOTREAL".to_vec(),
    }
}

const TODAY: u32 = 20_000;
const TERM: Asker = Asker { may: true, granted: true };

fn table() -> Table {
    let mut t = Table::default();
    t.take_index(None).unwrap();
    t
}

#[test]
fn each_field_is_taken_at_its_limit_and_refused_one_past_it() {
    let label = "a".repeat(63);
    let host = format!("{label}.{label}.{label}.{}", "b".repeat(HOST_MAX - 3 * 64));
    assert_eq!(host.len(), HOST_MAX);
    assert_eq!(field::host(host.as_bytes()), Ok(()));
    assert_eq!(field::host(format!("{host}c").as_bytes()), Err(FieldError::Host));
    assert_eq!(field::host(format!("{}.x", "a".repeat(64)).as_bytes()), Err(FieldError::Host));
    let prefix = format!("/{}", "p".repeat(PREFIX_MAX - 1));
    assert!(field::path(prefix.as_bytes(), PREFIX_MAX).is_ok());
    assert!(field::path(format!("{prefix}p").as_bytes(), PREFIX_MAX).is_err());
    let path = format!("/{}", "q".repeat(PATH_MAX - 1));
    assert!(field::path(path.as_bytes(), PATH_MAX).is_ok());
    assert!(field::path(format!("{path}q").as_bytes(), PATH_MAX).is_err());
    assert_eq!(field::user("u".repeat(USER_MAX).as_bytes()), Ok(()));
    assert_eq!(field::user("u".repeat(USER_MAX + 1).as_bytes()), Err(FieldError::User));
    assert_eq!(field::token("t".repeat(TOKEN_MAX).as_bytes()), Ok(()));
    assert_eq!(field::token("t".repeat(TOKEN_MAX + 1).as_bytes()), Err(FieldError::Token));
    for empty in [field::host(b""), field::user(b""), field::token(b"")] {
        assert!(empty.is_err());
    }
}

#[test]
fn hosts_users_and_tokens_refuse_what_would_break_a_header_or_a_match() {
    for h in ["GitHub.com", "a..b", ".a", "a.", "-a.com", "a-.com", "a_b.com", "a b", "a:443"] {
        assert_eq!(field::host(h.as_bytes()), Err(FieldError::Host), "{h}");
    }
    for u in ["a:b", "a\nb", "a\0", "\u{7f}"] {
        assert_eq!(field::user(u.as_bytes()), Err(FieldError::User), "{u:?}");
    }
    for t in ["a\rb", "a\nb", "a\0b", "a b", "é"] {
        assert_eq!(field::token(t.as_bytes()), Err(FieldError::Token), "{t:?}");
    }
}

#[test]
fn every_spelling_that_could_climb_or_alias_a_path_is_refused() {
    for p in [
        "/a..;/b",
        "/a;b",
        "",
        "NON-OS",
        "//NON-OS",
        "/NON-OS//x",
        "/NON-OS/",
        "/./x",
        "/x/..",
        "/x/../y",
        "/%2e%2e/x",
        "/%2E/x",
        "/a%2fb",
        "/a%2Fb",
        "/a%5cb",
        "/a\\b",
        "/a b",
        "/a\tb",
        "/é",
    ] {
        assert!(field::path(p.as_bytes(), PATH_MAX).is_err(), "{p:?}");
    }
    for p in ["/", "/NON-OS", "/NON-OS/microkernel.git/info/refs", "/a%20b", "/a.b/c..d"] {
        assert!(field::path(p.as_bytes(), PATH_MAX).is_ok(), "{p:?}");
    }
}

#[test]
fn a_prefix_covers_whole_segments_only() {
    let under = |a: &str, b: &str| field::under(a.as_bytes(), b.as_bytes()).unwrap();
    assert!(under("/NON-OS", "/NON-OS/microkernel.git/info/refs"));
    assert!(under("/NON-OS", "/NON-OS"));
    assert!(under("/", "/anything/at/all"));
    assert!(!under("/NON-OS", "/NON-OSX/repo.git"), "a longer segment is another name");
    assert!(!under("/NON-OS", "/non-os/repo.git"), "segments are case-sensitive");
    assert!(!under("/NON-OS/a", "/NON-OS"));
    assert!(field::under(b"/NON-OS", b"/NON-OS/../x").is_err());
}

#[test]
fn a_sealed_plaintext_reads_back_whole_and_nothing_else_does() {
    let mut e = entry("github.com", "/NON-OS", TODAY + 30);
    e.generation = 9;
    e.enrolled_day = TODAY;
    let bytes = plain::encode(3, &e);
    let (slot, back) = plain::decode(&bytes).expect("reads back");
    assert_eq!(slot, 3);
    assert_eq!((back.generation, back.enrolled_day, back.expiry_day), (9, TODAY, TODAY + 30));
    assert_eq!(
        (&back.host, &back.prefix, &back.user, &back.token[..]),
        (&e.host, &e.prefix, &e.user, &e.token[..])
    );
    // Any cut, any trailing byte, another version: refused.
    for n in 0..bytes.len() {
        assert!(plain::decode(&bytes[..n]).is_none(), "cut at {n}");
    }
    let mut longer = bytes.clone();
    longer.push(0);
    assert!(plain::decode(&longer).is_none());
    let mut v2 = bytes.clone();
    v2[0] = 2;
    assert!(plain::decode(&v2).is_none());
    // A field that breaks its rule inside a well-formed frame.
    let bad = entry("GitHub.com", "/NON-OS", 0);
    assert!(plain::decode(&plain::encode(0, &bad)).is_none());
}

#[test]
fn an_entry_with_every_field_at_its_bound_encodes_to_max_len_and_reads_back() {
    let label = "a".repeat(63);
    let host = format!("{label}.{label}.{label}.{}", "b".repeat(HOST_MAX - 3 * 64));
    let mut e = entry(&host, &format!("/{}", "p".repeat(PREFIX_MAX - 1)), u32::MAX);
    e.user = vec![b'u'; USER_MAX];
    e.token = vec![b't'; TOKEN_MAX];
    e.generation = u32::MAX;
    assert!(e.check().is_ok());
    let bytes = plain::encode(SLOTS as u8 - 1, &e);
    assert_eq!(bytes.len(), plain::MAX_LEN);
    let (slot, back) = plain::decode(&bytes).expect("reads back");
    assert_eq!((slot, back.token.len()), (SLOTS as u8 - 1, TOKEN_MAX));
}

#[test]
fn the_index_reads_back_and_refuses_a_slot_ahead_of_its_counter() {
    let mut i = Index::default();
    assert_eq!(i.issue(2), Some(1));
    assert_eq!(i.issue(5), Some(2));
    assert_eq!(Index::decode(&i.encode()), Some(i));
    let mut bad = i.encode();
    bad[1..5].copy_from_slice(&2u32.to_le_bytes()); // next = 2, but slot 5 holds 2
    assert_eq!(Index::decode(&bad), None);
    assert_eq!(Index::decode(&i.encode()[..Index::LEN - 1]), None);
    let mut spent = Index { next: u32::MAX, slots: [0; SLOTS] };
    assert_eq!(spent.issue(0), None);
}

#[test]
fn nothing_is_enrolled_or_loaded_before_an_index_and_only_one_index_is_taken() {
    let mut t = Table::default();
    assert_eq!(t.enrol(entry("github.com", "/x", 0), TODAY), Err(Refusal::NoIndex));
    t.take_index(None).unwrap();
    assert!(matches!(t.take_index(None), Err(Refusal::Stale)));
}

#[test]
fn enrolling_the_same_host_and_prefix_replaces_and_the_table_fills_at_sixteen() {
    let mut t = table();
    let a = t.enrol(entry("github.com", "/NON-OS", 0), TODAY).unwrap();
    let b = t.enrol(entry("github.com", "/NON-OS", 0), TODAY).unwrap();
    assert_eq!(a, b, "replaced in place");
    assert_eq!(t.len(), 1);
    let other_host = t.enrol(entry("gitlab.com", "/NON-OS", 0), TODAY).unwrap();
    assert_ne!(other_host, a, "another host is another entry");
    for i in 2..SLOTS {
        t.enrol(entry("github.com", &format!("/r{i}"), 0), TODAY).unwrap();
    }
    assert_eq!(t.enrol(entry("github.com", "/full", 0), TODAY), Err(Refusal::Full));
    // An expiry already past is refused at enrolment.
    let mut t = table();
    assert_eq!(t.enrol(entry("github.com", "/x", TODAY - 1), TODAY), Err(Refusal::Invalid));
}

#[test]
fn only_the_latest_blob_for_a_slot_loads_even_after_removal_and_reenrolment() {
    let mut t = table();
    let slot = t.enrol(entry("github.com", "/NON-OS", 0), TODAY).unwrap();
    let g1 = t.list().next().unwrap().entry.generation;
    let old = plain::encode(slot, t.list().next().unwrap().entry);
    // Replaced: a new generation.
    t.enrol(entry("github.com", "/NON-OS", 0), TODAY).unwrap();
    let g2 = t.list().next().unwrap().entry.generation;
    assert!(g2 > g1);
    let index = *t.index().unwrap();
    // A fresh boot with the current index: the replaced blob is refused.
    let mut boot = Table::default();
    boot.take_index(Some(index)).unwrap();
    let (s, e) = plain::decode(&old).unwrap();
    assert_eq!(boot.load(s, e), Err(Refusal::Stale));
    // Removed, then the slot enrolled again: the first blob still refused,
    // because generations are never handed out twice.
    t.remove(slot, g2).unwrap();
    t.enrol(entry("github.com", "/other", 0), TODAY).unwrap();
    let mut boot = Table::default();
    boot.take_index(Some(*t.index().unwrap())).unwrap();
    let (s, e) = plain::decode(&old).unwrap();
    assert_eq!(boot.load(s, e), Err(Refusal::Stale));
    // A blob loads once; a second copy of it is refused.
    let current = plain::encode(slot, t.list().next().unwrap().entry);
    let (s, e) = plain::decode(&current).unwrap();
    boot.load(s, e).unwrap();
    let (s, e) = plain::decode(&current).unwrap();
    assert_eq!(boot.load(s, e), Err(Refusal::Stale));
}

fn ready() -> Table {
    let mut t = table();
    t.enrol(entry("github.com", "/NON-OS", TODAY + 10), TODAY).unwrap();
    t
}

#[test]
fn a_release_needs_every_rule_to_hold_and_says_which_failed() {
    let path = b"/NON-OS/microkernel.git/git-receive-pack";
    let mut t = ready();
    let (user, token) = t.release(TERM, b"https", b"github.com", path, TODAY).unwrap();
    assert_eq!((user, token), (&b"ada"[..], &b"github_pat_TESTTOKENNOTREAL"[..]));
    let mut t = ready();
    let not_allowed = Asker { may: false, granted: true };
    assert_eq!(
        t.release(not_allowed, b"https", b"github.com", path, TODAY),
        Err(Refusal::NotAllowed)
    );
    assert_eq!(t.release(TERM, b"https", b"gitlab.com", path, TODAY), Err(Refusal::NoEntry));
    assert_eq!(
        t.release(TERM, b"https", b"github.com", b"/NON-OSX/r.git", TODAY),
        Err(Refusal::NoEntry)
    );
    assert_eq!(
        t.release(TERM, b"https", b"github.com", b"/NON-OS/../x", TODAY),
        Err(Refusal::Invalid)
    );
    assert_eq!(t.release(TERM, b"https", b"GitHub.com", path, TODAY), Err(Refusal::Invalid));
    // Expiry is the last day it may be used.
    assert!(t.release(TERM, b"https", b"github.com", path, TODAY + 10).is_ok());
    assert_eq!(t.release(TERM, b"https", b"github.com", path, TODAY + 11), Err(Refusal::Expired));
    // A clock set back before the last release, or the enrolment, refuses.
    let mut t = ready();
    assert!(t.release(TERM, b"https", b"github.com", path, TODAY + 5).is_ok());
    assert_eq!(t.release(TERM, b"https", b"github.com", path, TODAY + 4), Err(Refusal::Clock));
    let mut t = ready();
    assert_eq!(t.release(TERM, b"https", b"github.com", path, TODAY - 1), Err(Refusal::Clock));
    // Without the person's grant in the asker's workbench (or with the
    // asker in no workbench) nothing is released, and nothing about what is
    // held shows: no entry, an expired entry and a clock refusal all answer
    // NoConsent alike, so a workbench never granted cannot probe for which
    // hosts and repositories the person holds tokens.
    let ungranted = Asker { may: true, granted: false };
    let mut t = ready();
    assert_eq!(t.release(ungranted, b"https", b"github.com", path, TODAY), Err(Refusal::NoConsent));
    assert_eq!(t.release(ungranted, b"https", b"gitlab.com", path, TODAY), Err(Refusal::NoConsent));
    assert_eq!(
        t.release(ungranted, b"https", b"github.com", b"/NON-OSX/r.git", TODAY),
        Err(Refusal::NoConsent)
    );
    assert_eq!(
        t.release(ungranted, b"https", b"github.com", path, TODAY + 11),
        Err(Refusal::NoConsent)
    );
    assert_eq!(
        t.release(ungranted, b"https", b"github.com", path, TODAY - 1),
        Err(Refusal::NoConsent)
    );
    // Behind the grant the same cases are told apart, for git to say which.
    assert_eq!(t.release(TERM, b"https", b"gitlab.com", path, TODAY), Err(Refusal::NoEntry));
    assert_eq!(t.release(TERM, b"https", b"github.com", path, TODAY + 11), Err(Refusal::Expired));
    assert_eq!(t.release(TERM, b"https", b"github.com", path, TODAY - 1), Err(Refusal::Clock));
}

#[test]
fn a_token_is_released_for_https_alone() {
    let path = b"/NON-OS/microkernel.git/git-receive-pack";
    let mut t = ready();
    for scheme in [&b"http"[..], b"HTTPS", b"https ", b"git", b"ssh", b""] {
        assert_eq!(
            t.release(TERM, scheme, b"github.com", path, TODAY),
            Err(Refusal::Insecure),
            "{scheme:?}"
        );
    }
    assert!(t.release(TERM, b"https", b"github.com", path, TODAY).is_ok());
}

#[test]
fn the_longest_matching_prefix_wins() {
    let mut t = table();
    t.enrol(entry("github.com", "/NON-OS", 0), TODAY).unwrap();
    let mut narrow = entry("github.com", "/NON-OS/microkernel.git", 0);
    narrow.token = b"narrow".to_vec();
    t.enrol(narrow, TODAY).unwrap();
    let got = t
        .release(TERM, b"https", b"github.com", b"/NON-OS/microkernel.git/info/refs", TODAY)
        .unwrap();
    assert_eq!(got.1, b"narrow");
    let got =
        t.release(TERM, b"https", b"github.com", b"/NON-OS/other.git/info/refs", TODAY).unwrap();
    assert_eq!(got.1, b"github_pat_TESTTOKENNOTREAL");
}

#[test]
fn removal_needs_the_current_generation() {
    let mut t = ready();
    let (slot, g) = {
        let l = t.list().next().unwrap();
        (l.slot, l.entry.generation)
    };
    assert_eq!(t.remove(slot, g + 1), Err(Refusal::NoEntry));
    assert_eq!(t.remove(slot, g), Ok(()));
    assert_eq!(t.index().unwrap().slots[slot as usize], 0);
    assert_eq!(t.remove(slot, g), Err(Refusal::NoEntry));
    assert!(t.is_empty());
}

#[test]
fn every_frame_is_refused_short_of_its_last_field_or_with_a_byte_past_it() {
    let mut enrol = 7u32.to_le_bytes().to_vec();
    enrol.extend_from_slice(&0u32.to_le_bytes());
    wire::put_short(&mut enrol, b"github.com").unwrap();
    wire::put_long(&mut enrol, b"/NON-OS").unwrap();
    wire::put_short(&mut enrol, b"ada").unwrap();
    wire::put_long(&mut enrol, b"tok").unwrap();
    let parse = |b: &[u8]| {
        wire::caller(b).and_then(|(_, f)| wire::parse_enrol(f).map(|e| e.token.to_vec()))
    };
    assert_eq!(parse(&enrol), Some(b"tok".to_vec()));
    for n in 0..enrol.len() {
        assert!(parse(&enrol[..n]).is_none(), "cut at {n}");
    }
    let mut longer = enrol.clone();
    longer.push(0);
    assert!(parse(&longer).is_none());
    // There is no consent op any more; 44 is not one of the ops.
    assert!(!wire::OPS.contains(&44));
    // INDEX's flag is 0 or 1; RELEASE and LIST take nothing extra.
    assert_eq!(wire::parse_index(Frame(&[0])), Some(None));
    assert_eq!(wire::parse_index(Frame(&[2])), None);
    assert_eq!(wire::parse_index(Frame(&[0, 0])), None);
    assert_eq!(wire::parse_list(Frame(&[0])), None);
    let mut rel = vec![];
    wire::put_short(&mut rel, b"https").unwrap();
    wire::put_short(&mut rel, b"github.com").unwrap();
    wire::put_long(&mut rel, b"/NON-OS").unwrap();
    assert!(wire::parse_release(Frame(&rel)).is_some());
    rel.push(9);
    assert!(wire::parse_release(Frame(&rel)).is_none());
    // A field too long for its length prefix is refused, not cut.
    assert!(wire::put_short(&mut Vec::new(), &[0; 256]).is_none());
}

#[test]
fn an_entry_wipes_its_token_and_drop_does_so() {
    let mut e = entry("github.com", "/x", 0);
    assert!(e.token.iter().any(|&b| b != 0));
    e.wipe_token();
    assert!(e.token.iter().all(|&b| b == 0));
    let src = include_str!("../../nonos_gitcred/src/entry.rs");
    let at = src.find("impl Drop for Entry").expect("Drop impl gone");
    assert!(src[at..].contains("self.wipe_token();"), "Drop no longer wipes the token");
}
