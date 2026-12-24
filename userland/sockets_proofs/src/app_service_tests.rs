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

//! Which app a caller is, for the network its grant names: by the pid its
//! service is registered under, never by what the caller says; and only a
//! service on the signed peer list of net.sockets is ever looked up, so a
//! name the kernel would refuse is neither asked nor logged.

#[path = "../../capsule_net_sockets/src/server/handlers/app_service.rs"]
mod app_service;

use std::cell::RefCell;

use app_service::{covers, listed, service_of, PEERS};

fn registry(names: &'static [(&'static [u8], u32)]) -> impl Fn(&[u8]) -> Option<u32> {
    move |s| names.iter().find(|(n, _)| *n == s).map(|(_, p)| *p)
}

#[test]
fn a_caller_is_the_app_registered_under_its_pid() {
    let r = registry(&[(b"app.browser", 40), (b"app.nonos_wallet", 41), (b"app.video_player", 42)]);
    assert_eq!(service_of(40, &r), Some(&b"app.browser"[..]));
    assert_eq!(service_of(41, &r), Some(&b"app.nonos_wallet"[..]));
    assert_eq!(service_of(42, &r), Some(&b"app.video_player"[..]));
}

#[test]
fn a_caller_that_is_no_app_or_pid_0_is_none() {
    let r = registry(&[(b"app.browser", 40), (b"app.terminal", 43)]);
    assert_eq!(service_of(43, &r), None, "the Terminal has no switch of its own");
    assert_eq!(service_of(99, &r), None);
    assert_eq!(service_of(0, registry(&[(b"app.browser", 0)])), None);
}

/* Every name the walk asks the registry, in order. */
fn asked(
    pid: u32,
    names: &'static [(&'static [u8], u32)],
) -> (Option<&'static [u8]>, Vec<Vec<u8>>) {
    let seen = RefCell::new(Vec::new());
    let r = registry(names);
    let found = service_of(pid, |s| {
        seen.borrow_mut().push(s.to_vec());
        r(s)
    });
    (found, seen.into_inner())
}

#[test]
fn a_name_off_the_peer_list_is_never_looked_up() {
    let (found, seen) = asked(77, &[(b"tool.qwen", 77)]);
    assert_eq!(found, None, "a caller no lookup may name is no app, as when refused");
    assert!(!seen.iter().any(|s| s == b"tool.qwen"), "tool.qwen was asked: {seen:?}");
    assert!(seen.iter().all(|s| listed(s)), "every name asked is on the list: {seen:?}");
}

#[test]
fn a_caller_that_is_no_app_asks_every_listed_app_once() {
    let (found, seen) = asked(5, &[]);
    assert_eq!(found, None);
    let listed_apps: Vec<Vec<u8>> = nonos_policy_proto::apps::OPTIONAL
        .iter()
        .flat_map(|a| a.services.iter())
        .filter(|s| listed(s))
        .map(|s| s.to_vec())
        .collect();
    assert_eq!(seen, listed_apps);
    assert!(seen.contains(&b"app.browser".to_vec()), "the app.* services are still asked");
    assert!(seen.contains(&b"app.video_player".to_vec()));
}

#[test]
fn a_listed_app_is_still_found_and_a_wrong_service_is_not_it() {
    let (found, _) = asked(40, &[(b"app.browser", 40), (b"tool.qwen", 41)]);
    assert_eq!(found, Some(&b"app.browser"[..]));
    let (found, _) = asked(41, &[(b"app.browser", 40), (b"tool.qwen", 41)]);
    assert_eq!(found, None, "the pid behind a name off the list is not taken for an app");
    let (found, seen) = asked(40, &[(b"app.browser", 40)]);
    assert_eq!((found, seen.len()), (Some(&b"app.browser"[..]), 1), "the walk stops at the app");
}

#[test]
fn an_entry_covers_as_the_kernel_reads_it() {
    assert!(covers("app.*", b"app.browser"));
    assert!(covers("app.*", b"app"));
    assert!(covers("app.*", b"app.media.video"));
    assert!(!covers("app.*", b"apps.browser"), "a root covers only below a dot");
    assert!(!covers("app.*", b"ap"));
    assert!(!covers("app.*", b"tool.qwen"));
    assert!(covers("policy", b"policy"));
    assert!(!covers("policy", b"policy.x"), "a plain entry is that name alone");
    assert!(!covers("policy", b"polic"));
}

/* The list is the one net.sockets is signed with: its Capsule.mk line, and
 * the kernel's reading of an entry (src/services/registry/peer_rule.rs). */
#[test]
fn the_list_is_the_signed_one() {
    let mk = include_str!("../../capsule_net_sockets/Capsule.mk");
    let line = mk.lines().find(|l| l.starts_with("CAPSULE_IPC_PEERS")).expect("the peer list");
    let signed: Vec<&str> = line.split(":=").nth(1).expect("a value").split_whitespace().collect();
    assert_eq!(PEERS, signed.as_slice());
    let rule = include_str!("../../../src/services/registry/peer_rule.rs");
    for kernel in [
        "match entry.strip_suffix(\".*\")",
        "name == prefix",
        "name.starts_with(prefix) && name.as_bytes().get(prefix.len()) == Some(&b'.')",
        "None => entry == name,",
    ] {
        assert!(rule.contains(kernel), "the kernel rule changed: {kernel}");
    }
}
