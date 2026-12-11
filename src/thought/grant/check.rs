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

//! `check`: one request against the grants of a thought.

use super::types::{Grants, Refusal, Request};

/// Allowed, or refused with what was asked, to be recorded. A tool past 63
/// names no bit and is refused.
pub fn check(g: &Grants, r: Request) -> Result<(), Refusal> {
    let ok = match r {
        Request::Open(l) | Request::Recall(l) => g.covers(l),
        Request::Tool(t) => t < 64 && (g.tools >> t) & 1 == 1,
        Request::Network => g.network,
    };
    if ok {
        Ok(())
    } else {
        Err(Refusal(r))
    }
}
