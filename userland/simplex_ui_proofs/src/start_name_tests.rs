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

//! The name for the core's first start: taken only when asked, only as the
//! kernel admits the word, and typed into its own field, which starts empty.

use crate::model::focus::{Focus, Key};
use crate::model::says::KEPT_ENDED;
use crate::model::start::{Phase, Start, DID_NOT_START, EVERY_MS, LOOK_MS, MAX_STARTS};
use crate::model::start_name::{word, NAME_MAX, WORD_MAX};
use crate::model::state::Model;
use crate::start_tests::launch_at;
use alloc::string::String;

#[test]
fn a_name_is_taken_only_when_asked_and_only_as_the_kernel_admits_it() {
    let mut s = Start::new();
    assert!(!s.named("Ada"), "not asked yet");
    assert_eq!(word("Ada").map(|w| w.len()), Some(23));
    assert_eq!(word(&"x".repeat(NAME_MAX)).map(|w| w.len()), Some(WORD_MAX));
    assert_eq!(word(&"x".repeat(NAME_MAX + 1)), None);
    assert_eq!(word("   "), None);
    assert_eq!(word("A\u{0}b"), None);
    assert_eq!(word("A\nb"), None);
}

#[test]
fn the_name_field_takes_keys_alone_and_enter_gives_it() {
    let mut m = Model::new();
    m.focus = Focus::Name;
    assert!(m.name.is_empty(), "no name is put in for the person");
    for ch in "Ada".chars() {
        assert!(m.on_key(Key::Char(ch)));
    }
    assert!(!m.on_key(Key::Tab) && !m.on_key(Key::Search));
    assert!(m.on_key(Key::Backspace) && m.name == "Ad");
    assert!(m.compose.is_empty() && m.search.is_empty());
    assert!(m.on_key(Key::Enter));
    assert_eq!(m.focus, Focus::Named);
    m.focus = Focus::Name;
    m.insert(&"y".repeat(NAME_MAX + 9));
    assert_eq!(m.name.len(), NAME_MAX);
}

#[test]
fn a_named_core_that_keeps_ending_stops_and_a_refusal_stops() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, 0);
    let (_, at) = launch_at(&mut s, at + LOOK_MS, 0);
    assert_eq!(s.phase, Phase::Ask);
    assert!(s.named("Ada"));
    let mut at = at + EVERY_MS;
    for _ in 0..MAX_STARTS {
        let (w, then) = launch_at(&mut s, at, 0);
        assert_eq!(w.as_deref(), Some("--user-display-name=Ada"), "each start has the name");
        at = then + LOOK_MS;
    }
    s.tick(at);
    assert_eq!(s.phase, Phase::Stopped(DID_NOT_START));
    let mut r = Start::new();
    launch_at(&mut r, 0, -1);
    assert!(matches!(r.phase, Phase::Stopped(_)));
}

/// Each kind of name as the pinned core answered it on its first start on
/// the host: taken, it listened; refused, it ended before it listened.
#[test]
fn a_name_the_core_refuses_is_never_handed_to_it() {
    use crate::model::start_name::{core_takes, CORE_CHARS};
    let taken = ["Alice Smith", "Ålice", "\u{1F600} smile", "a:b", "a<b", " Ada ", "hourname1"];
    for name in taken {
        assert!(core_takes(name), "{name:?}");
    }
    let long = "x".repeat(CORE_CHARS + 1);
    let long_wide = "Å".repeat(CORE_CHARS + 1);
    let refused = [
        "@bob",
        "#x",
        "a'b",
        "a#b",
        "a@b",
        "a,b",
        "a\"b",
        "a\u{a0}b",
        "a  b",
        "a\u{200B}b",
        "a`b",
        "a/b",
        "_x",
        "-x",
        "a.b",
        &long,
        &long_wide,
    ];
    for name in refused {
        assert!(!core_takes(name), "{name:?}");
    }
    assert!(core_takes(&"x".repeat(CORE_CHARS)) && core_takes(&"Å".repeat(CORE_CHARS)));
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, 0);
    launch_at(&mut s, at + LOOK_MS, 0);
    assert_eq!(s.phase, Phase::Ask);
    assert!(!s.named("@bob"), "refused before the core is started with it");
    assert_eq!(s.phase, Phase::Ask, "asked again");
    assert!(s.named("bob"));
    assert_eq!(s.phase, Phase::Launch(Some("--user-display-name=bob".into())));
}

/// The sentence asked again with says what the core takes and what to do.
#[test]
fn the_rule_asked_again_with_says_what_to_type() {
    use crate::model::says::NAME_RULE;
    assert!(NAME_RULE.contains("at most 50 characters") && NAME_RULE.contains("type another"));
    for c in ['#', '@', ',', '.', '/', '\'', '"', '`'] {
        assert!(NAME_RULE.contains(c), "{c}");
    }
}

/// A start brought to the point where its core ended unnamed, as one with
/// no profile does.
fn ended_unnamed() -> Start {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, 0);
    let (_, _) = launch_at(&mut s, at + LOOK_MS, 0);
    assert_eq!(s.phase, Phase::Ask);
    s
}

#[test]
fn chats_the_box_keeps_are_never_asked_a_new_name_over() {
    let mut s = ended_unnamed();
    let mut m = Model::new();
    m.home = String::from("saved");
    assert!(m.holds_kept());
    assert!(m.ended_kept(&mut s));
    assert_eq!(s.phase, Phase::Stopped(KEPT_ENDED));
    assert_eq!(m.notice, KEPT_ENDED);
    assert_ne!(m.focus, Focus::Name, "the name field is not opened over kept chats");
    // Stopped, it is tried again by itself.
    assert!(s.again_in(0).is_some());
}

#[test]
fn only_chats_the_box_said_it_keeps_count_as_kept() {
    let mut m = Model::new();
    assert!(!m.holds_kept(), "before the box answers nothing is known kept");
    m.home = String::from("live");
    assert!(!m.holds_kept(), "live chats are of no profile the disk holds");
    for word in ["saved", "not saved yet", "saving", "saved, nearly out of room"] {
        m.home = String::from(word);
        assert!(m.holds_kept(), "{word}");
    }
}

#[test]
fn the_window_stops_on_kept_chats_before_it_would_ask_a_name() {
    let ui = include_str!("../../capsule_simplex_ui/src/ui/start.rs");
    let kept = ui.find("(Phase::Ask, _) if model.holds_kept() => return model.ended_kept(start),");
    let ask = ui.find("(Phase::Ask, f) if f != Focus::Name => return model.asked_name(),");
    assert!(matches!((kept, ask), (Some(k), Some(a)) if k < a), "kept chats are looked at first");
}
