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
//! run on the host: EPERM to every caller where the route is not granted;
//! with it granted, the start rule first (EPERM), then the form word
//! (EINVAL), then the name (ENOENT), a case with a later error too
//! answering the earlier one. The root is held in tool_route.

use super::named_fixture::{admitted, ask, packs, refused, word, BAD, GOOD};
#[cfg(not(feature = "nonos-dev-attest"))]
use crate::security::local_build::named_pack::PACKS;
#[cfg(not(feature = "nonos-dev-attest"))]
use crate::security::local_build::named_rule::named;
use crate::security::local_build::named_rule::{decide, gate, Caller, Refusal};
use crate::security::local_build::named_rule::{GRANTED, GRANTED_ROUTE, ROUTE};
use crate::security::local_build::named_word::{Word, NAMED_FORM, NAME_MAX};

#[cfg(not(feature = "nonos-dev-attest"))]
#[test]
fn every_caller_is_eperm_on_a_kernel_the_route_is_not_granted_on() {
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
                let a = ask("go-test", name);
                assert_eq!(named(c, w, a, &packs), Err(Refusal::Perm), "{c:?} {w:?}");
                assert_eq!(named(c, w, a, PACKS), Err(Refusal::Perm), "{c:?} {w:?}");
                // ROUTE is the one route a kernel build can name.
                assert_eq!(decide(ROUTE, c, w, a, &packs), Err(Refusal::Perm));
                assert_eq!(gate(ROUTE, c, w).err(), Some(Refusal::Perm));
            }
        }
    }
}

#[test]
fn a_granted_route_starts_a_name_of_the_pack_of_the_caller() {
    let packs = packs();
    for name in ["compile", "asm", "link"] {
        let (go, a) = (admitted("go-test"), ask("go-test", name.as_bytes()));
        let got = decide(GRANTED_ROUTE, &go, word(name.as_bytes()), a, &packs);
        assert_eq!(got.map(|n| n.image.name), Ok(name));
    }
    let cc = ask("cc-test", b"lld");
    let got = decide(GRANTED_ROUTE, &admitted("cc-test"), word(b"lld"), cc, &packs);
    assert_eq!(got.map(|n| n.image.bytes), Ok(&b"\x7fELF lld"[..]));
}

#[test]
fn eperm_comes_before_einval_and_enoent() {
    let packs = packs();
    for c in refused() {
        for (w, name) in
            [(GOOD, &b"compile"[..]), (BAD, b"compile"), (GOOD, b"nope"), (BAD, b"nope")]
        {
            let a = ask("go-test", name);
            assert_eq!(decide(GRANTED_ROUTE, &c, w, a, &packs), Err(Refusal::Perm), "{c:?}");
        }
    }
    let untreed = Caller { tree: None, ..admitted("go-test") };
    let (compile, nope) = (ask("go-test", b"compile"), ask("go-test", b"nope"));
    assert_eq!(decide(GRANTED_ROUTE, &untreed, GOOD, compile, &packs), Err(Refusal::Perm));
    assert_eq!(decide(GRANTED_ROUTE, &untreed, BAD, nope, &packs), Err(Refusal::Perm));
}

#[test]
fn einval_comes_before_enoent() {
    let packs = packs();
    let (go, nope) = (admitted("go-test"), ask("go-test", b"nope"));
    let compile = ask("go-test", b"compile");
    assert_eq!(decide(GRANTED_ROUTE, &go, BAD, nope, &packs), Err(Refusal::Inval));
    assert_eq!(decide(GRANTED_ROUTE, &go, BAD, compile, &packs), Err(Refusal::Inval));
    assert_eq!(decide(GRANTED_ROUTE, &go, word(b"nope"), nope, &packs), Err(Refusal::NoEnt));
    // An unclaimed bit, stdin route 3 or a name past NAME_MAX, with a name
    // no pack carries, is EINVAL, never ENOENT.
    let long = [b'a'; NAME_MAX as usize + 1];
    for w in [Word { reserved: NAMED_FORM | 1 << 31, ..word(b"nope") }, BAD] {
        assert_eq!(decide(GRANTED_ROUTE, &go, w, nope, &packs), Err(Refusal::Inval), "{w:?}");
    }
    let long_asked = ask("go-test", &long);
    assert_eq!(decide(GRANTED_ROUTE, &go, word(&long), long_asked, &packs), Err(Refusal::Inval));
}

#[test]
fn a_name_of_another_length_than_the_word_is_einval() {
    let packs = packs();
    let go = admitted("go-test");
    for (w, name) in [(word(b"asm"), &b"compile"[..]), (GOOD, b"asm"), (GOOD, b"compile\0")] {
        let a = ask("go-test", name);
        assert_eq!(decide(GRANTED_ROUTE, &go, w, a, &packs), Err(Refusal::Inval), "{name:?}");
    }
    let none = ask("go-test", b"");
    assert_eq!(decide(GRANTED_ROUTE, &go, word(b""), none, &packs), Err(Refusal::Inval), "no name");
}

#[test]
fn the_gate_answers_before_the_name_is_read() {
    let go = admitted("go-test");
    assert_eq!(gate(ROUTE, &go, GOOD).err(), (!GRANTED).then_some(Refusal::Perm));
    assert_eq!(gate(GRANTED_ROUTE, &refused()[0], BAD).err(), Some(Refusal::Perm));
    assert_eq!(gate(GRANTED_ROUTE, &go, BAD).err(), Some(Refusal::Inval));
    assert!(gate(GRANTED_ROUTE, &go, GOOD).is_ok_and(|t| std::ptr::eq(t, go.tree.expect("a tree"))));
}
