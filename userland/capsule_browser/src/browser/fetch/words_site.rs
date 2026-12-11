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

//! The fetch error sentences for codes on the way to the site itself:
//! sockets, the address, the size of the page and TLS.

use alloc::format;
use alloc::string::String;

/// The sentence for a fetch of `host` that stopped with `code` on the
/// way to the site: sockets, the address, size and TLS. None for a code
/// said elsewhere.
pub(super) fn words(code: &str, host: &str) -> Option<String> {
    Some(match code {
        "socket failed" => String::from(
            "net.sockets would not open a connection; it may have run out. Try again in a moment.",
        ),
        "net.sockets unavailable" => String::from(
            "The network service net.sockets is not running, so no page can be fetched. It may \
             still be starting; try again in a moment.",
        ),
        "bad url" => String::from("That address could not be read. Check it and try again."),
        "not a web address" => String::from(
            "This browser opens web addresses, http and https, only; that address is not one.",
        ),
        "response too large" => {
            String::from("The page is larger than 4 MB, the most this browser reads.")
        }
        "tls init failed" => format!(
            "A secure connection to {host} could not be started: the browser could not build \
             its first message (no random numbers, or a name too long to send)."
        ),
        "tls handshake failed" => format!(
            "A secure connection to {host} could not be set up: its handshake did not complete."
        ),
        "tls handshake refused" => format!(
            "{host} refused the secure connection. It may need something this browser does not \
             offer."
        ),
        "tls too slow" => format!(
            "The signature {host} sent could not be checked in time, so nothing was sent. \
             Reload to try again."
        ),
        "tls record failed" => format!(
            "A secure record from {host} could not be decrypted, so what came was dropped. \
             Reload to try again."
        ),
        "tls flight too large" => {
            format!("{host} sent a handshake larger than the 512 KB this browser accepts.")
        }
        _ => return None,
    })
}
