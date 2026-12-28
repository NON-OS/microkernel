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
//! A card's buttons: the one its stage offers, and Remove once installed.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::{Button, Kind, Rect, State as Look};

use crate::store::listing::Listing;
use crate::store::progress::Progress;

use super::super::bytes::as_str;

/// The install action, filled rather than lettered where it is the offer:
/// a coloured word is not obviously a control. `look` is the pointer's; a
/// disabled action ignores it.
pub(super) fn action(
    fb: &mut PaintBuffer,
    l: &Listing,
    (x, y, w, h): (u32, u32, u32, u32),
    look: Look,
) {
    let (kind, disabled) = match l.progress {
        p if p.uninstalled() && l.ready => (Kind::Primary, false),
        Progress::Installed => (Kind::Primary, false),
        Progress::Queued | Progress::Installing | Progress::Copying | Progress::Removing => {
            (Kind::Plain, false)
        }
        p if p.needs_installed_system() => (Kind::Secondary, true),
        p if p.retryable() => (Kind::Danger, false),
        Progress::Refused | Progress::Failed(_) | Progress::Idle | Progress::Removed => {
            (Kind::Secondary, false)
        }
    };
    let look = Look { disabled, ..look };
    let button = Button::new(as_str(l.progress.button(l.ready))).kind(kind).state(look);
    button.draw(fb, Rect { x, y, w, h });
}

/// Remove, beside the action once a listing is installed.
pub(super) fn remove(fb: &mut PaintBuffer, (x, y, w, h): (u32, u32, u32, u32), look: Look) {
    Button::new("Remove").kind(Kind::Danger).state(look).draw(fb, Rect { x, y, w, h });
}
