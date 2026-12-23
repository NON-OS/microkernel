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

//! What a change on the page is kept as, so the shell puts it back at the
//! next start (its server/display_replay.rs): the four values of a display
//! as its DisplayAccessN.

use nonos_policy_proto::display_access::{DisplayAccess, ACCESS_FIELDS};
use nonos_policy_proto::Field;

use super::knobs::AccessPage;

/// The field and value the page's display is kept as; None for values the
/// compositor would not take, or that were never read from it.
pub fn kept(page: &AccessPage) -> Option<(Field, u8)> {
    let k = &page.knobs;
    let a = DisplayAccess {
        filter: k.filter,
        contrast: k.contrast,
        magnify: k.magnify,
        follow: k.follow,
    };
    let field = *ACCESS_FIELDS.get(page.output as usize)?;
    a.pack().filter(|_| page.read).map(|v| (field, v))
}
