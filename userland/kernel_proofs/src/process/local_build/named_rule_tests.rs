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

//! The named start of a tool image (src/security/local_build/named_rule.rs)
//! run on the host: EPERM to every caller while the route is not granted;
//! with it granted, the start rule first (EPERM), then the form word
//! (EINVAL), then the name (ENOENT), a case with a later error too
//! answering the earlier one.

use super::named_fixture::{admitted, packs, refused, word, BAD, GOOD};
use crate::security::local_build::named_pack::PACKS;
use crate::security::local_build::named_rule::{decide, gate, named, Caller, Refusal};
use crate::security::local_build::named_rule::{GRANTED, GRANTED_ROUTE, ROUTE};
use crate::security::local_build::named_word::{Word, NAMED_FORM, NAME_MAX};

#[test]
fn every_caller_is_eperm_until_the_route_is_granted() {
    assert!(!GRANTED && PACKS.is_empty());
    let packs = packs();
    let mut callers = refused();
    for tool in ["go-test", "cc-test", "rustc-test"] {
        callers.push(admitted(tool));
    }
    callers.push(Caller { tree: None, ..admitted("go-test") });
    for c in &callers {
        for name in [&b"compile"[..], b"lld", b"nope", b""] {
            for w in [GOOD, BAD, word(name)] {
                assert_eq!(named(c, w, name, &packs), Err(Refusal::Perm), "{c:?} {w:?}");
                assert_eq!(named(c, w, name, PACKS), Err(Refusal::Perm), "{c:?} {w:?}");
                // ROUTE is the one route a kernel build can name.
                assert_eq!(decide(ROUTE, c, w, name, &packs), Err(Refusal::Perm));
                assert_eq!(gate(ROUTE, c, w).err(), Some(Refusal::Perm));
            }
        }
    }
}

#[test]
fn a_granted_route_starts_a_name_of_the_pack_of_the_caller() {
    let packs = packs();
    for name in ["compile", "asm", "link"] {
        let got = decide(
            GRANTED_ROUTE,
            &admitted("go-test"),
            word(name.as_bytes()),
            name.as_bytes(),
            &packs,
        );
        assert_eq!(got.map(|i| i.name), Ok(name));
    }
    let got = decide(GRANTED_ROUTE, &admitted("cc-test"), word(b"lld"), b"lld", &packs);
    assert_eq!(got.map(|i| i.bytes), Ok(&b"\x7fELF lld"[..]));
}

#[test]
fn eperm_comes_before_einval_and_enoent() {
    let packs = packs();
    for c in refused() {
        for (w, name) in
            [(GOOD, &b"compile"[..]), (BAD, b"compile"), (GOOD, b"nope"), (BAD, b"nope")]
        {
            assert_eq!(decide(GRANTED_ROUTE, &c, w, name, &packs), Err(Refusal::Perm), "{c:?}");
        }
    }
    let untreed = Caller { tree: None, ..admitted("go-test") };
    assert_eq!(decide(GRANTED_ROUTE, &untreed, GOOD, b"compile", &packs), Err(Refusal::Perm));
    assert_eq!(decide(GRANTED_ROUTE, &untreed, BAD, b"nope", &packs), Err(Refusal::Perm));
}

#[test]
fn einval_comes_before_enoent() {
    let packs = packs();
    let go = admitted("go-test");
    assert_eq!(decide(GRANTED_ROUTE, &go, BAD, b"nope", &packs), Err(Refusal::Inval));
    assert_eq!(decide(GRANTED_ROUTE, &go, BAD, b"compile", &packs), Err(Refusal::Inval));
    assert_eq!(decide(GRANTED_ROUTE, &go, word(b"nope"), b"nope", &packs), Err(Refusal::NoEnt));
    // An unclaimed bit, stdin route 3 or a name past NAME_MAX, with a name
    // no pack carries, is EINVAL, never ENOENT.
    let long = [b'a'; NAME_MAX as usize + 1];
    for w in [Word { reserved: NAMED_FORM | 1 << 31, ..word(b"nope") }, BAD] {
        assert_eq!(decide(GRANTED_ROUTE, &go, w, b"nope", &packs), Err(Refusal::Inval), "{w:?}");
    }
    assert_eq!(decide(GRANTED_ROUTE, &go, word(&long), &long, &packs), Err(Refusal::Inval));
}

#[test]
fn a_name_of_another_length_than_the_word_is_einval() {
    let packs = packs();
    let go = admitted("go-test");
    for (w, name) in [(word(b"asm"), &b"compile"[..]), (GOOD, b"asm"), (GOOD, b"compile\0")] {
        assert_eq!(decide(GRANTED_ROUTE, &go, w, name, &packs), Err(Refusal::Inval), "{name:?}");
    }
    assert_eq!(decide(GRANTED_ROUTE, &go, word(b""), b"", &packs), Err(Refusal::Inval), "no name");
}

#[test]
fn the_gate_answers_before_the_name_is_read() {
    let go = admitted("go-test");
    assert_eq!(gate(ROUTE, &go, GOOD).err(), Some(Refusal::Perm));
    assert_eq!(gate(GRANTED_ROUTE, &refused()[0], BAD).err(), Some(Refusal::Perm));
    assert_eq!(gate(GRANTED_ROUTE, &go, BAD).err(), Some(Refusal::Inval));
    assert!(gate(GRANTED_ROUTE, &go, GOOD).is_ok_and(|t| std::ptr::eq(t, go.tree.expect("a tree"))));
}
