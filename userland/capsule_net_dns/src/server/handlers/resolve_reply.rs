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

//! Which datagram from the server ends a lookup, and with what.

use crate::dns::{first_address, question_matches, Answer, Header, RCODE_NO_ERROR, RCODE_NXDOMAIN};
use crate::protocol::{E_BAD_ANSWER, E_NXDOMAIN, E_SERVFAIL, E_TIMEOUT};

/*
 * Only a response to this query, with its id and its question, is read any
 * further; anything else from the server's address and port, malformed or
 * not, is ignored and the wait goes on (E_TIMEOUT). It used to be parsed
 * first and a parse failure taken as the server's answer, so one stray or
 * forged packet ended the lookup as SERVFAIL. One that is ours but whose
 * answer cannot be read fails its check, said as that (E_BAD_ANSWER) and
 * not as the server refusing the name.
 */
pub(super) fn parse_response(query: &[u8], payload: &[u8], xid: u16) -> Result<Answer, u16> {
    let ours = Header::parse(payload)
        .is_some_and(|h| h.is_response() && h.id == xid && question_matches(query, payload));
    if !ours {
        return Err(E_TIMEOUT);
    }
    let (hdr, answer) = first_address(payload).map_err(|_| E_BAD_ANSWER)?;
    if hdr.rcode() == RCODE_NXDOMAIN {
        return Err(E_NXDOMAIN);
    }
    if hdr.rcode() != RCODE_NO_ERROR {
        return Err(E_SERVFAIL);
    }
    answer.ok_or(E_NXDOMAIN)
}
