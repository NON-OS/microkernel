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

//! `skip_questions`: past the question section of a DNS message, to where
//! its answers start (RFC 1035 4.1.2).

use super::error::ParseError;
use crate::dns::skip;

/// Past the first question's type and class, then past any further questions.
pub(super) fn skip_questions(
    message: &[u8],
    after_name: usize,
    qdcount: u16,
) -> Result<usize, ParseError> {
    let mut pos = after_name;
    for i in 0..qdcount {
        if i > 0 {
            pos = skip(message, pos)?;
        }
        if pos + 4 > message.len() {
            return Err(ParseError::Truncated);
        }
        pos += 4;
    }
    Ok(pos)
}
