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

use super::tls;
use super::types::{Fetch, Phase};
use crate::browser::http::response::{has_headers, is_complete};

/// Out of time. A response whose headers are in is kept as far as it got,
/// and marked cut short when it is not whole, so the reader is told how
/// much arrived rather than shown part of a page as all of it; anything
/// else stops with `reason`, and a handshake that never verified is not
/// verified now just to look for headers.
pub(super) fn expire(f: &mut Fetch, reason: &'static str) {
    if f.phase != Phase::ReadBody {
        return f.stop(reason);
    }
    let (headed, whole) = match f.tls.is_some() {
        true => tls::plain(f).map_or((false, false), |p| (has_headers(p), is_complete(p))),
        false => (has_headers(&f.buf), is_complete(&f.buf)),
    };
    if !headed {
        return f.stop(reason);
    }
    f.truncated |= !whole;
    f.cut = (!whole).then_some(reason);
    f.phase = if f.tls.is_some() { Phase::Decrypt } else { Phase::Done };
}
