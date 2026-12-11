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
//! What the card says of the release being rebuilt elsewhere, from the
//! release registry on the chain the listing is sold on (OP_GET_REBUILT).
//! Nothing is said of a release that names no anchor.

use nonos_market_proto::Rebuilt;

pub const REPRODUCED: &str =
    "Rebuilt elsewhere: bonded machines rebuilt these exact bytes from the published source.";
pub const NOT_REPRODUCED: &str =
    "Not rebuilt elsewhere: no bonded machine has proven these bytes rebuild from their source.";
pub const UNREAD: &str = "Rebuilt elsewhere: the release registry has not been read yet.";
pub const WITHDRAWN: &str =
    "Withdrawn: a jury found these bytes do not rebuild from their source. It is not installed.";

/// The sentence, and whether it is good news. None when nothing is said.
pub fn said(rebuilt: Option<Rebuilt>) -> Option<(&'static str, bool)> {
    match rebuilt? {
        Rebuilt::NoAnchor => None,
        Rebuilt::Unread => Some((UNREAD, false)),
        Rebuilt::Reproduced => Some((REPRODUCED, true)),
        Rebuilt::NotReproduced => Some((NOT_REPRODUCED, false)),
        Rebuilt::Withdrawn => Some((WITHDRAWN, false)),
    }
}
