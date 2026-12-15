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

//! The named start of a tool image holds the root of its child by the rule
//! of the tool form (src/security/local_build/named_rule.rs, child_root.rs;
//! C1 of the go run page): between the form word and the name, so a bad
//! root is EINVAL before a name is looked up, and EPERM still comes first.

use super::super::local_build::named_fixture::{admitted, packs, refused, run, word};
use super::root_cases::{
    admitted as good_roots, refused as bad_roots, step_one as at_or_above, RUN,
};
use crate::security::local_build::child_root::child_root;
use crate::security::local_build::named_rule::{decide, Asked, Caller, Named, Refusal};
use crate::security::local_build::named_rule::{GRANTED, GRANTED_ROUTE, ROUTE};
use crate::security::local_build::named_word::Word;
use crate::security::local_build::rules::{CORE_EXEC, LOCAL_CEILING, LOCAL_SIGN, PROCESS_SPAWN};
use crate::security::local_build::tool_admit::{step_one, EINVAL};

/// The well-formed word for `root` and `name`: their lengths.
fn word_for(root: &[u8], name: &[u8]) -> Word {
    Word { manifest_len: root.len() as u32, ..word(name) }
}

fn ask(c: &Caller, root: &[u8], name: &[u8]) -> Result<String, Refusal> {
    let packs = packs();
    let got = decide(GRANTED_ROUTE, c, word_for(root, name), Asked { root, name }, &packs);
    got.map(|n| n.root)
}

fn all_bad() -> Vec<Vec<u8>> {
    let mut out = bad_roots();
    out.extend(at_or_above().into_iter().map(String::into_bytes));
    out
}

#[test]
fn a_bad_root_is_einval_before_the_name_is_looked_up() {
    assert_eq!(run("cc-test"), RUN);
    let cc = admitted("cc-test");
    for root in all_bad() {
        for name in [&b"lld"[..], b"nope", b"compile"] {
            let got = ask(&cc, &root, name);
            assert_eq!(got, Err(Refusal::Inval), "{:?}", String::from_utf8_lossy(&root));
        }
    }
}

#[test]
fn a_good_root_gives_the_image_and_the_root_normalized() {
    let cc = admitted("cc-test");
    let packs = packs();
    for (root, want) in good_roots() {
        let a = Asked { root: &root, name: b"lld" };
        let got = decide(GRANTED_ROUTE, &cc, word_for(&root, b"lld"), a, &packs);
        let image = &packs[1].images[0];
        assert_eq!(got, Ok(Named { image, root: want }));
        assert_eq!(ask(&cc, &root, b"nope"), Err(Refusal::NoEnt));
    }
}

#[test]
fn a_root_of_another_length_than_the_word_is_einval() {
    let cc = admitted("cc-test");
    let (root, _) = &good_roots()[0];
    let packs = packs();
    for len in [0, root.len() - 1, root.len() + 1] {
        let w = Word { manifest_len: len as u32, ..word(b"lld") };
        let got = decide(GRANTED_ROUTE, &cc, w, Asked { root, name: b"lld" }, &packs);
        assert_eq!(got, Err(Refusal::Inval), "{len}");
    }
}

#[test]
fn eperm_comes_before_a_bad_root() {
    for c in refused() {
        for root in all_bad().iter().take(4) {
            assert_eq!(ask(&c, root, b"compile"), Err(Refusal::Perm));
        }
    }
    let (cc, packs) = (admitted("cc-test"), packs());
    for (root, _) in good_roots() {
        let a = Asked { root: &root, name: b"lld" };
        let got = decide(ROUTE, &cc, word_for(&root, b"lld"), a, &packs);
        assert_eq!(got.err(), (!GRANTED).then_some(Refusal::Perm));
    }
    let rootless = Caller { root: None, ..cc };
    assert_eq!(ask(&rootless, &good_roots()[0].0, b"lld"), Err(Refusal::Inval));
}

#[test]
fn the_tool_form_and_the_named_form_hold_one_rule() {
    let cc = admitted("cc-test");
    let held = LOCAL_CEILING | PROCESS_SPAWN | LOCAL_SIGN;
    let mut cases: Vec<Vec<u8>> = all_bad();
    cases.extend(good_roots().into_iter().map(|(r, _)| r));
    for root in cases {
        let rule = child_root(Some(RUN), &root);
        let len = root.len() as u32;
        let tool = step_one(false, CORE_EXEC, held, Some(RUN), len, || Ok(root.clone()));
        // Admitted by all three with one root, or EINVAL by all three.
        assert_eq!(tool.map(|f| f.root).ok(), rule, "{root:?}");
        assert_eq!(ask(&cc, &root, b"lld").ok(), rule, "{root:?}");
        if rule.is_none() {
            let tool = step_one(false, CORE_EXEC, held, Some(RUN), len, || Ok(root.clone()));
            assert_eq!(
                (tool.err(), ask(&cc, &root, b"lld").err()),
                (Some(EINVAL), Some(Refusal::Inval))
            );
        }
    }
}
