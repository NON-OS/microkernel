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

//! Why a TLS session to a directory or a gateway was refused, in words,
//! from the stage https_stage.rs numbers it by. Only a chain that verified
//! for the name at the time of the clock ever carries a byte, so each of
//! these ends the session; the words say which way it ended.

/// The words for a session that gave up at `stage`; None for a body
/// length, which is a session that worked.
pub fn why(stage: u64, worked: bool) -> Option<&'static [u8]> {
    if worked {
        return None;
    }
    Some(match stage {
        1 => b"the TLS session could not be started",
        2 => b"the connection was lost or too slow during the TLS session",
        3 => b"the TLS handshake broke off",
        4 => {
            b"the certificate was refused: it is expired or not yet valid, \
is for another name, or its issuer is not one this system trusts"
        }
        5 => b"the answer was larger than this client accepts",
        6 => b"the server asked to start the handshake again, which this client does not do",
        100..=355 => b"the server ended the TLS handshake with an alert",
        _ => b"the TLS session ended for a reason this client does not name",
    })
}
