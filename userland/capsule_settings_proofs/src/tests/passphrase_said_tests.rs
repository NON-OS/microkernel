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

//! The Wi-Fi passphrase is never said or logged: the editor speaks fixed
//! words when it opens and when Tab shows or hides what was typed, the
//! spoken row it is typed on says only that one is being typed, no line
//! the panel says or logs reads the typed bytes, and leaving the page
//! wipes them as Escape and a join do.

use std::fs;
use std::path::Path;

use crate::wifi::pass_words::{line, shown_words, HIDDEN, OPENED, SHOWN};

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_settings/src");
const KEYS: &str =
    include_str!("../../../capsule_settings/src/settings/event/on_wifi_passphrase.rs");
const JOIN: &str = include_str!("../../../capsule_settings/src/settings/state/wifi/join.rs");
const SECTION: &str = include_str!("../../../capsule_settings/src/settings/state/set_section.rs");
const SPOKEN: &str = include_str!("../../../capsule_settings/src/settings/ui/spoken.rs");

/// The files that may hold the typed bytes: the keys and paste that fill
/// them, the wipe, the join that moves them out, and the masked row.
const READERS: [&str; 5] =
    ["on_wifi_passphrase.rs", "paste_target.rs", "pass.rs", "join.rs", "live_wifi.rs"];

#[test]
fn tab_says_whether_the_passphrase_shows_and_never_what_it_is() {
    assert_eq!(shown_words(true), SHOWN);
    assert_eq!(shown_words(false), HIDDEN);
    assert_eq!(line(SHOWN).bytes(), b"[SETTINGS] Wi-Fi: passphrase shown as typed\n");
    assert_eq!(line(HIDDEN).bytes(), b"[SETTINGS] Wi-Fi: passphrase hidden\n");
    assert_eq!(
        line(OPENED).bytes(),
        b"[SETTINGS] Wi-Fi: passphrase: type it, Tab shows it, Enter joins, Escape cancels\n"
    );
}

#[test]
fn the_editor_says_it_opened_and_tab_says_what_it_did() {
    let tab = KEYS.find("KEY_TAB =>").expect("Tab has its arm");
    let arm = &KEYS[tab..tab + KEYS[tab..].find("}").expect("the arm ends")];
    assert!(arm.contains("say_pass(shown_words(state.wifi_pass.shown))"), "{arm}");
    let open = JOIN.find("state.wifi_pass.active = true;").expect("the editor opens");
    assert!(JOIN[open..]
        .trim_start_matches("state.wifi_pass.active = true;")
        .trim_start()
        .starts_with("say_pass(OPENED);"));
}

#[test]
fn leaving_the_wifi_page_wipes_the_passphrase() {
    let body = &SECTION[SECTION.find("pub fn set_section").expect("set_section")..];
    let guard = body.find("if section != Section::Wifi {").expect("leaving Wi-Fi is seen");
    let wipe = body.find("clear_passphrase(state);").expect("and wipes");
    let set = body.find("state.section = section;").expect("the section is set");
    assert!(guard < wipe && wipe < set);
    assert!(!body[guard..wipe].contains('}'), "the wipe sits inside the guard");
}

#[test]
fn the_row_a_passphrase_is_typed_on_is_said_without_it() {
    let body = &SPOKEN[SPOKEN.find("fn live_line").expect("live_line")..];
    let guard = body
        .find("if matches!(live, Live::WifiJoin) && state.wifi_pass.active {")
        .expect("the row is caught while typing");
    let said = body.find("return format!(\"{label}: {TYPING}\");").expect("and said by name");
    let read = body.find("resolve(state, live)").expect("other rows are read");
    assert!(guard < said && said < read);
}

#[test]
fn no_line_said_or_logged_reads_what_was_typed() {
    let mut readers = Vec::new();
    walk(Path::new(SRC), &mut |name, text| {
        for l in text.lines().filter(|l| l.contains("wifi_pass.text")) {
            for out in ["say", "log(", "debug_line", "format!", "Line::", "print"] {
                assert!(!l.contains(out), "{name}: {l}");
            }
            if !readers.contains(&name.to_string()) {
                readers.push(name.to_string());
            }
        }
    });
    readers.sort();
    let mut want: Vec<String> = READERS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(readers, want, "a new reader of the typed bytes is checked here first");
}

fn walk(dir: &Path, each: &mut dyn FnMut(&str, &str)) {
    for e in fs::read_dir(dir).expect("the settings source").flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, each);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let text = fs::read_to_string(&p).expect("a source file");
            each(p.file_name().and_then(|n| n.to_str()).unwrap_or(""), &text);
        }
    }
}
