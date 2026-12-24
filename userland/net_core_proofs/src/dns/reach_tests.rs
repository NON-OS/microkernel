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
//! What net.core's resolver never says: a .onion name to any server, and a
//! A network that answers nothing past itself is told apart from one that
//! does, from the lookups apps already ask: nothing is sent to find out.

use super::reach::{local_name, outcome, own_address, Key, Outcome, Reach, Seen};

const HOME: Key = Key { generation: 1, ip: [192, 168, 1, 20], gw: [192, 168, 1, 1] };
const CAFE: Key = Key { generation: 1, ip: [10, 3, 0, 7], gw: [10, 3, 0, 1] };
const PUBLIC: [u8; 4] = [93, 184, 216, 34];

fn after(key: Key, ends: &[Outcome]) -> Reach {
    let mut seen = Seen::new();
    for &o in ends {
        seen.note(key, o);
    }
    seen.judge(key)
}

#[test]
fn nothing_is_claimed_before_a_lookup_ends() {
    assert_eq!(Seen::new().judge(HOME), Reach::Unknown);
    assert_eq!(after(HOME, &[Outcome::Answered]), Reach::Unknown);
}

#[test]
fn a_public_answer_is_the_internet_and_no_answer_is_none() {
    assert_eq!(after(HOME, &[Outcome::Public]), Reach::Out);
    assert_eq!(after(HOME, &[Outcome::Public, Outcome::Unanswered]), Reach::NoInternet);
    assert_eq!(after(HOME, &[Outcome::Unanswered, Outcome::Public]), Reach::Out);
    assert_eq!(after(HOME, &[Outcome::Unanswered, Outcome::Answered]), Reach::NoInternet);
}

// A sign-in page answers every name with its own address until the person
// signs in; a name that does not exist is still an answer from a server.
#[test]
fn a_sign_in_page_reads_as_no_internet_until_a_public_answer() {
    let portal = outcome(b"example.com", [10, 3, 0, 1]);
    assert_eq!(portal, Outcome::Captive);
    assert_eq!(after(CAFE, &[portal]), Reach::NoInternet);
    assert_eq!(after(CAFE, &[portal, Outcome::Public]), Reach::Out);
    assert_eq!(after(CAFE, &[Outcome::Public, portal]), Reach::Out);
}

// The printer, the NAS or the router's own page live on the network itself.
#[test]
fn a_local_name_with_a_local_address_says_nothing_either_way() {
    for name in [
        &b"printer"[..],
        b"nas.local",
        b"router.lan",
        b"box.home.arpa",
        b"srv.INTERNAL",
        b"pi.home.",
    ] {
        assert!(local_name(name), "{:?}", core::str::from_utf8(name));
        assert_eq!(outcome(name, [192, 168, 1, 5]), Outcome::Answered);
    }
    assert_eq!(after(HOME, &[outcome(b"nas.local", [192, 168, 1, 5])]), Reach::Unknown);
    assert!(!local_name(b"example.com") && !local_name(b"nas.example.org"));
    assert_eq!(outcome(b"nas.local", PUBLIC), Outcome::Public);
}

#[test]
fn a_lease_with_no_gateway_leads_nowhere() {
    let island = Key { gw: [0; 4], ..HOME };
    assert_eq!(Seen::new().judge(island), Reach::NoInternet);
    assert_eq!(after(island, &[Outcome::Public]), Reach::NoInternet);
}

// What one network showed is not carried to the next.
#[test]
fn a_new_link_or_lease_starts_unknown() {
    let mut seen = Seen::new();
    seen.note(CAFE, Outcome::Unanswered);
    assert_eq!(seen.judge(CAFE), Reach::NoInternet);
    assert_eq!(seen.judge(HOME), Reach::Unknown);
    assert_eq!(seen.judge(Key { generation: 2, ..CAFE }), Reach::Unknown);
    seen.note(HOME, Outcome::Public);
    assert_eq!(seen.judge(HOME), Reach::Out);
    assert_eq!(seen.judge(CAFE), Reach::Unknown);
}

#[test]
fn only_addresses_no_internet_host_has_are_the_networks_own() {
    for ip in [
        [10, 0, 0, 1],
        [172, 16, 0, 1],
        [172, 31, 255, 255],
        [192, 168, 0, 1],
        [100, 64, 0, 1],
        [100, 127, 1, 1],
        [169, 254, 1, 1],
        [127, 0, 0, 1],
        [0, 0, 0, 0],
    ] {
        assert!(own_address(ip), "{ip:?}");
    }
    for ip in [
        PUBLIC,
        [172, 15, 0, 1],
        [172, 32, 0, 1],
        [100, 63, 0, 1],
        [100, 128, 0, 1],
        [1, 1, 1, 1],
        [8, 8, 8, 8],
    ] {
        assert!(!own_address(ip), "{ip:?}");
    }
}

const NET_CORE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_net_core/src");

fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
        }
    }
}

// The judgment is fed by lookups an app asked, as they end, and by nothing
// net.core sends itself: no probe of a host the person did not choose, and
// nothing opened on the screen for them.
#[test]
fn the_judgment_is_fed_only_by_lookups_that_end_and_sends_nothing() {
    let mut all = Vec::new();
    sources(std::path::Path::new(NET_CORE), &mut all);
    let noting: Vec<&str> = all
        .iter()
        .filter(|(_, s)| s.contains("reach_now::note"))
        .map(|(p, _)| p.as_str())
        .collect();
    assert!(noting.len() == 1 && noting[0].ends_with("dns/settle.rs"), "{noting:?}");
    let settle = &all.iter().find(|(p, _)| p.ends_with("dns/settle.rs")).unwrap().1;
    assert_eq!(settle.matches("note(").count(), 3);
    for (p, s) in
        all.iter().filter(|(p, _)| p.ends_with("dns/reach.rs") || p.ends_with("dns/reach_now.rs"))
    {
        for word in ["socket", "send", "ask(", "udp", "tcp", "spawn", "browser", "connect"] {
            let code: String = s.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
            assert!(!code.contains(word), "{p} uses {word}");
        }
    }
}

fn sign_in_after(key: Key, ends: &[Outcome]) -> bool {
    let mut seen = Seen::new();
    for &o in ends {
        seen.note(key, o);
    }
    seen.wants_sign_in(key)
}

// Only a network that answers public names with its own addresses is said
// to want a sign-in; one that answers nothing has no internet, and says no
// more than that.
#[test]
fn only_a_network_answering_for_every_name_wants_a_sign_in() {
    let portal = outcome(b"example.com", [10, 3, 0, 1]);
    assert!(sign_in_after(CAFE, &[portal]));
    assert!(sign_in_after(CAFE, &[portal, Outcome::Answered]));
    assert!(sign_in_after(CAFE, &[portal, Outcome::Unanswered]));
    assert!(!sign_in_after(CAFE, &[Outcome::Unanswered]));
    assert!(!sign_in_after(CAFE, &[]));
    assert!(!sign_in_after(HOME, &[outcome(b"printer.lan", [192, 168, 1, 9])]));
}

// Once the person has signed in, a public answer ends it, and a later
// answer from the network's own address does not bring it back while the
// internet is reached.
#[test]
fn a_public_answer_ends_the_sign_in() {
    let portal = outcome(b"example.com", [10, 3, 0, 1]);
    assert!(!sign_in_after(CAFE, &[portal, Outcome::Public]));
    assert!(!sign_in_after(CAFE, &[Outcome::Public, portal]));
    assert!(!sign_in_after(CAFE, &[portal, Outcome::Public, Outcome::Answered]));
}

// A new lease, or no gateway at all, starts again: a sign-in seen on one
// network is not said of the next.
#[test]
fn a_sign_in_belongs_to_one_lease() {
    let portal = outcome(b"example.com", [10, 3, 0, 1]);
    let mut seen = Seen::new();
    seen.note(CAFE, portal);
    assert!(seen.wants_sign_in(CAFE));
    let next = Key { generation: 2, ..CAFE };
    assert!(!seen.wants_sign_in(next));
    seen.note(next, Outcome::Answered);
    assert!(!seen.wants_sign_in(CAFE) && !seen.wants_sign_in(next));
    let no_way_out = Key { gw: [0; 4], ..CAFE };
    let mut seen = Seen::new();
    seen.note(no_way_out, portal);
    assert_eq!(seen.judge(no_way_out), Reach::NoInternet);
    assert!(seen.wants_sign_in(no_way_out));
}
