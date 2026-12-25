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

#![cfg(test)]
//! Which tab out of view is unloaded to save memory, and when; and that
//! the window unloads one when room runs short, loads it again when it is
//! shown, and keeps what the reader would miss.

use crate::browser::ui::tab_rest::{pick, Seen, FULL, ROOM_FLOOR, UNLOADED};

const SHORT: u64 = ROOM_FLOOR - 1;

fn idle(used: u32) -> Seen {
    Seen { kept: true, busy: false, saving: false, used }
}

#[test]
fn nothing_is_unloaded_with_room_at_or_above_the_floor() {
    let tabs = [idle(3), idle(1), idle(2)];
    assert_eq!(pick(ROOM_FLOOR, 0, &tabs), None);
    assert_eq!(pick(u64::MAX, 0, &tabs), None);
    assert_eq!(pick(SHORT, 0, &tabs), Some(1));
    assert_eq!(pick(0, 0, &tabs), Some(1));
}

#[test]
fn the_tab_in_view_longest_ago_goes_first() {
    let tabs = [idle(9), idle(4), idle(7), idle(2), idle(5)];
    assert_eq!(pick(SHORT, 0, &tabs), Some(3));
    let tabs = [idle(9), idle(4), idle(7), idle(8), idle(5)];
    assert_eq!(pick(SHORT, 0, &tabs), Some(1));
}

#[test]
fn the_tab_in_view_is_never_unloaded() {
    let tabs = [idle(0), idle(5)];
    assert_eq!(pick(0, 0, &tabs), Some(1));
    assert_eq!(pick(0, 1, &tabs), Some(0));
    assert_eq!(pick(0, 0, &[idle(0)]), None);
    assert_eq!(pick(0, 0, &[]), None);
}

#[test]
fn a_tab_loading_saving_or_holding_no_page_stays() {
    let busy = Seen { busy: true, ..idle(0) };
    let saving = Seen { saving: true, ..idle(0) };
    let empty = Seen { kept: false, ..idle(0) };
    assert_eq!(pick(0, 0, &[idle(9), busy, saving, empty]), None);
    assert_eq!(pick(0, 0, &[idle(9), busy, saving, empty, idle(8)]), Some(4));
}

#[test]
fn the_reader_is_told_plainly() {
    assert!(UNLOADED.contains("unloaded to save memory"));
    assert!(UNLOADED.contains("loading again"));
    assert!(FULL.contains("Close a tab"));
}

const SWITCH: &str = include_str!("../../capsule_browser/src/browser/tab_switch.rs");
const CLOSE: &str = include_str!("../../capsule_browser/src/browser/tab_close.rs");
const TICK: &str = include_str!("../../capsule_browser/src/browser/app/tick_tabs.rs");
const UNLOAD: &str = include_str!("../../capsule_browser/src/browser/tab_unload.rs");
const TABS: &str = include_str!("../../capsule_browser/src/browser/tabs.rs");

#[test]
fn the_window_unloads_when_room_runs_short_and_reloads_on_show() {
    assert!(TICK.contains("tabs.unload_one(crate::browser::mem_room::room_now());"));
    for (name, src) in [("switch", SWITCH), ("close", CLOSE)] {
        let shown = src.find("show(self.active_mut());").expect(name);
        let back = src.find("come_back(self.active_mut());").expect(name);
        assert!(shown < back, "{name}: shown, then loaded again");
    }
    assert!(SWITCH.contains("self.active_mut().used = used.saturating_add(1);"));
    assert!(UNLOAD.contains("if i >= self.list.len() || i == self.active {"));
}

#[test]
fn an_unloaded_tab_keeps_its_place_and_lets_go_of_its_page() {
    for kept in ["title", "ui.current_url", "ui.last_target", "ui.history", "scope", "proxy"] {
        let line = format!("core::mem::swap(&mut s.{kept}, &mut old.{kept});");
        assert!(UNLOAD.contains(&line), "{kept} is kept");
    }
    assert!(UNLOAD.contains("s.group = old.group;"));
    assert!(UNLOAD.contains("s.scope.forget_faces();"));
    /* The engine goes before the DOM it points into (tab_focus release). */
    assert!(UNLOAD.contains("release(core::mem::replace(old, s));"));
    assert!(UNLOAD.contains("s.suppress_history_push = true;"));
    assert!(UNLOAD.contains("Some((String::from(UNLOADED),"));
}

#[test]
fn a_tab_past_the_most_is_refused_in_words() {
    assert!(TABS.contains("pub const MAX_TABS: usize = 10;"));
    assert!(TABS.contains("ui.notice = Some((String::from(FULL), until));"));
}
