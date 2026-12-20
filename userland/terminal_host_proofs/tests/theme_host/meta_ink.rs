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
//! The text beside a command block against the two block tints.

use nonos_toolkit::theme::contrast::{at_least, BODY};

use crate::meta_ink::duration_ink;
use crate::shade::elevate;
use crate::support::profiles;

/// Every ink the meta draws text in (the time in `dim`, the duration in the
/// ink of its status) clears the body floor, 4.5:1, on both zebra tints of
/// every profile: the running one too, whose stripe colour does not.
#[test]
fn meta_text_clears_the_body_floor_on_both_block_tints() {
    for (name, t) in profiles() {
        for mag in [5, 13] {
            let tint = elevate(t.bg, mag);
            for (role, ink) in [
                ("time", t.dim),
                ("ok", duration_ink(t.ok, false, t.dim)),
                ("err", duration_ink(t.err, false, t.dim)),
                ("running", duration_ink(t.run, true, t.dim)),
            ] {
                assert!(
                    at_least(ink, tint, BODY),
                    "{name}.{role}: {ink:#010X} on tint {tint:#010X} is under 4.5:1"
                );
            }
        }
    }
}
