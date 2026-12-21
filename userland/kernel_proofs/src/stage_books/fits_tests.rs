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
//! Minor 2 of the hostile review: an image past the share of its class or
//! past what one account may hold can never be charged on this machine, so
//! step 3 refuses it (ENOMEM) before an entry or a promise is taken.

#[path = "../../../../src/syscall/microkernel/capsule_load/staged/class.rs"]
mod class;

use super::bounds_tests::CLASSES;
use super::stage_bounds::{account_frames, share, Pages};
use class::fits;

#[test]
fn an_image_past_the_frames_its_class_can_ever_be_charged_is_refused_at_step_three() {
    for usable in [8_192, 65_536, 262_144, 1 << 20, 1 << 24] {
        for class in CLASSES {
            let most = share(class, usable).min(account_frames(class, usable));
            if let Some(p) = Pages::new(most) {
                assert!(fits(class, p, usable), "{class:?} at {usable}: its own bound");
            }
            if let Some(p) = Pages::new(most + 1) {
                assert!(!fits(class, p, usable), "{class:?} at {usable}: one frame past");
            }
        }
    }
}

/// The kernel asks it in `admit`, the steps 2 and 3 `sequence.rs` runs before
/// the take, after the bound of the class.
#[test]
fn step_three_asks_the_share_after_the_bound_of_the_class() {
    let call = include_str!("../../../../src/syscall/microkernel/capsule_load/staged/call.rs");
    let at = |s: &str| call.find(s).unwrap_or_else(|| panic!("no {s}"));
    let bound = at("Pages::of_image(class, len).ok_or(ERRNO_INVAL)?;");
    let share = at("fits(class, pages, stage::usable()).then_some(()).ok_or(ERRNO_NOMEM)?;");
    assert!(bound < share && share < at("Ok((Call { parent, class, account, pages }, len))"));
}
