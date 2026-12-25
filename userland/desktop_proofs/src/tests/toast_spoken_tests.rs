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

//! A toast as a screen reader hears it: once, as it goes up, its level, its
//! words as the panel shows them, then how many others are up with it. A
//! repeat of one still up says nothing again.

use crate::sound::said;
use crate::toast_state::toast::{UptimeMs, TOAST_LIFETIME_MS, TOAST_TEXT_MAX};
use crate::toast_state::toasts::ToastQueue;
use crate::toast_state::NotifyLevel;

#[test]
fn each_toast_is_said_once_with_its_level_words_and_the_others_up() {
    let mut q = ToastQueue::new();
    q.push(b"Terminal opened", NotifyLevel::Info, UptimeMs(0));
    q.push(b"Battery low", NotifyLevel::Warn, UptimeMs(1));
    q.push(b"Battery low", NotifyLevel::Warn, UptimeMs(2));
    q.push(b"Files: the copy stopped.", NotifyLevel::Error, UptimeMs(3));
    assert_eq!(
        said(),
        [
            "[TOAST] Note: Terminal opened.",
            "[TOAST] Warning: Battery low. 1 more.",
            "[TOAST] Error: Files: the copy stopped. 2 more.",
        ],
        "a repeat still up is not said again, and words ending in a stop take no second"
    );
}

#[test]
fn a_notice_that_waits_is_said_when_it_goes_up_beside_the_others() {
    let mut q = ToastQueue::new();
    for (i, t) in [&b"one"[..], b"two", b"three", b"four"].into_iter().enumerate() {
        q.push(t, NotifyLevel::Info, UptimeMs(i as i64));
    }
    let last = said().last().cloned();
    assert_eq!(last.as_deref(), Some("[TOAST] Note: three. 2 more."), "four waits, unsaid");
    q.expire(UptimeMs(TOAST_LIFETIME_MS));
    assert_eq!(said().last().map(String::as_str), Some("[TOAST] Note: four. 2 more."));
}

#[test]
fn the_words_said_are_the_words_the_panel_shows() {
    let long = [b'w'; TOAST_TEXT_MAX + 20];
    let mut q = ToastQueue::new();
    q.push(&long, NotifyLevel::Warn, UptimeMs(0));
    let shown = q.iter_live().next().map(|t| t.text[..t.len].to_vec()).unwrap_or_default();
    let line = format!("[TOAST] Warning: {}.", String::from_utf8_lossy(&shown));
    assert_eq!(said(), [line], "cut where the toast is cut, and no further");
}

#[test]
fn a_state_put_up_in_place_of_the_one_it_supersedes_is_said_as_the_new_value() {
    let mut q = ToastQueue::new();
    q.replace(b"Volume 40%", NotifyLevel::Info, UptimeMs(0), |t| t.starts_with(b"Volume"));
    q.replace(b"Volume 50%", NotifyLevel::Info, UptimeMs(1), |t| t.starts_with(b"Volume"));
    assert_eq!(said(), ["[TOAST] Note: Volume 40%.", "[TOAST] Note: Volume 50%."]);
}
