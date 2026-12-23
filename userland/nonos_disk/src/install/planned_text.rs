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

//! Why no toolchains go down, in the words both installers print.

use core::fmt;

use super::planned::NoTools;

impl fmt::Display for NoTools {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoTools::Refused(why) => write!(f, "not copied: {why}"),
            NoTools::Unread(e) => write!(f, "not copied: {e}"),
            NoTools::Unlisted => f.write_str("none on this stick"),
            NoTools::TooSmall => f.write_str("not copied: the disk is too small for them"),
            NoTools::RefusedAtCopy(why) => write!(f, "left out at the copy: {why}"),
            NoTools::NoPartition => {
                f.write_str("none: this disk has no partition for them; a new install adds one")
            }
        }
    }
}
