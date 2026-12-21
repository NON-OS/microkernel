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

//! `nonos dev ask` on the host: the Rust template moves `keep its own
//! files` from needs to may ask for and reads back so, comments kept; a
//! phrase in neither list joins may ask for; and run, an unknown phrase,
//! one asked already or a manifest that does not read are each refused
//! with nothing written.

use nonos_dev::{ask, bits_of, parse, scaffold, Language, NotAsked, Why};

fn template() -> String {
    scaffold("hello", Language::Rust)
        .unwrap()
        .into_iter()
        .find(|(p, _)| *p == "app.manifest")
        .unwrap()
        .1
}

#[test]
fn a_needed_phrase_moves_to_may_ask_for_and_the_rest_is_kept() {
    let before = template();
    let (after, m) = ask(before.as_bytes(), "keep its own files").unwrap();
    let keep = bits_of("keep its own files").unwrap();
    assert_eq!((m.required & keep, m.optional), (0, keep));
    assert_eq!(m.required | keep, parse(before.as_bytes()).unwrap().required);
    assert!(
        after.contains("needs: run, talk to system services\nmay ask for: keep its own files\n")
    );
    for line in before
        .lines()
        .filter(|l| l.starts_with('#') || l.starts_with("name") || l.starts_with("language"))
    {
        assert!(after.contains(line), "{line}");
    }
}

#[test]
fn a_phrase_in_neither_list_joins_may_ask_for() {
    let text = "# notes\nname : notes\nlanguage: rust\n needs : run\nmay ask for: talk to system services\n";
    let (after, m) = ask(text.as_bytes(), "keep its own files").unwrap();
    assert!(
        after.ends_with("may ask for: talk to system services, keep its own files\n"),
        "{after}"
    );
    let want = bits_of("talk to system services").unwrap() | bits_of("keep its own files").unwrap();
    assert_eq!(m.optional, want);
    assert!(after.starts_with("# notes\nname : notes\nlanguage: rust\n needs : run\n"));
}

#[test]
fn what_cannot_be_asked_is_refused() {
    let t = template();
    assert_eq!(ask(t.as_bytes(), "run").err(), Some(NotAsked::Run));
    assert_eq!(ask(t.as_bytes(), "fly").err(), Some(NotAsked::Unknown));
    let (once, _) = ask(t.as_bytes(), "keep its own files").unwrap();
    assert_eq!(ask(once.as_bytes(), "keep its own files").err(), Some(NotAsked::AskedAlready));
    let bad = ask(b"name: x\n", "keep its own files").err();
    assert!(matches!(bad, Some(NotAsked::Manifest(r)) if r.why == Why::Missing));
}
