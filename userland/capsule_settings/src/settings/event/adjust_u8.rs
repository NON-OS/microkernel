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

use nonos_policy_proto::{max_of, wallpapers_kept, Field};

use nonos_app_skeleton::log_line::{say, Line};

use crate::settings::ipc::op_get::op_get;
use crate::settings::ipc::op_set_u8;
use crate::settings::state::route_offer::route_max;
use crate::settings::state::status::StatusKind;
use crate::settings::state::{cached_value, store_value, FieldValue, State};

use super::auto_lock_said::auto_lock_said;
use super::clamp_u8::clamp_u8;
use super::report::report;

pub(super) fn adjust_u8(state: &mut State, field: Field, delta: i32) {
    let max = if field == Field::NetworkRoute { route_max() } else { max_of(field) } as i32;
    let current = match cached_value(state, field) {
        FieldValue::U8(v) => v as i32,
        _ => 0,
    };
    let next = if field == Field::Wallpaper {
        // Left and Right go round the wallpapers kept, and only those: one
        // not kept is never read into the session.
        let kept = match op_get(state.policy_port, Field::WallpapersKept) {
            Ok(FieldValue::U64(set)) => set,
            _ => wallpapers_kept::ALL,
        };
        let at = current.clamp(0, 255) as u8;
        if delta > 0 {
            wallpapers_kept::next(kept, at)
        } else {
            wallpapers_kept::prev(kept, at)
        }
    } else {
        clamp_u8((current + delta).max(0), max) as u8
    };
    match op_set_u8(state.policy_port, field, next) {
        Ok(()) => {
            store_value(state, field, FieldValue::U8(next));
            state.status.set(StatusKind::Ok, b"updated");
            // The serial line a gate reads back to know the size it set took.
            if field == Field::FontSize {
                let line = Line::new(b"SETTINGS").text(b"text size step ").num(i64::from(next));
                let _ = say(&line.text(b" of ").num(max as i64));
            }
            // The line a boot check reads back to know auto-lock is off.
            if field == Field::AutoLockTimeout {
                let (before, minutes, after) = auto_lock_said(next);
                let mut line = Line::new(b"SETTINGS").text(before);
                if let Some(m) = minutes {
                    line = line.num(i64::from(m));
                }
                let _ = say(&line.text(after));
            }
        }
        Err(e) => report(state, e),
    }
}
