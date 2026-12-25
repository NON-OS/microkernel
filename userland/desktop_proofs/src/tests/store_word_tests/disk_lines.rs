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

//! One disk line is up at a time (capsule_desktop_shell
//! server/disk_health.rs): saving off for the boot takes the place of the
//! warning that no disk is kept yet and of the waiting notice, and stays
//! held; the warning takes the place of the waiting notice.

use crate::store_state::disk_word::{NO_DISK_LINE, WAITING_LINE};
use crate::toast_state::toast::{UptimeMs, TOAST_HELD_MS, TOAST_LIFETIME_MS};
use crate::toast_state::toasts::ToastQueue;
use crate::toast_state::NotifyLevel;

const SHELL: &str = include_str!("../../../../capsule_desktop_shell/src/server/disk_health.rs");
const OFF: &[u8] = b"Saving off: a disk driver stopped";

fn live(q: &ToastQueue) -> Vec<Vec<u8>> {
    q.iter_live().map(|t| t.text[..t.len].to_vec()).collect()
}

#[test]
fn saving_off_takes_the_place_of_no_disk_and_stays_held() {
    let mut q = ToastQueue::new();
    q.push(WAITING_LINE, NotifyLevel::Info, UptimeMs(0));
    q.replace_held(NO_DISK_LINE, NotifyLevel::Warn, UptimeMs(1), |t| t == WAITING_LINE);
    assert_eq!(live(&q), [NO_DISK_LINE.to_vec()], "the waiting notice left up");
    q.replace_held(OFF, NotifyLevel::Warn, UptimeMs(2), |t| t == NO_DISK_LINE || t == WAITING_LINE);
    assert_eq!(live(&q), [OFF.to_vec()], "two saving off warnings up");
    q.expire(UptimeMs(2 + TOAST_LIFETIME_MS + 1));
    assert_eq!(live(&q), [OFF.to_vec()], "saving off up only as a passing notice");
    q.expire(UptimeMs(2 + TOAST_HELD_MS + 1));
    assert!(live(&q).is_empty());
}

#[test]
fn the_shell_puts_each_disk_line_up_in_place_of_the_last() {
    let flat: String = SHELL.split_whitespace().collect();
    let has = |s: &str| flat.contains(&s.split_whitespace().collect::<String>());
    let off = "ctx.toasts.replace_held(line, NotifyLevel::Warn, now, |t| { \
               t == NO_DISK_LINE || t == WAITING_LINE });";
    assert!(has(off), "saving off beside the no disk warning");
    assert!(has("TOLD_NO_DISK.store(false, Ordering::Relaxed);"), "a gone warning taken down");
    let no_disk =
        "ctx.toasts .replace_held(NO_DISK_LINE, NotifyLevel::Warn, now, |t| t == WAITING_LINE);";
    assert!(has(no_disk), "the waiting notice left beside the warning");
}
