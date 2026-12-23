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

// What a refusal from net.dns means, as getaddrinfo answers it. Two services
// answer to the name with codes that differ, and a runtime reads a code by
// their union (abi/services.toml [dns.status] and [dns.core_status]), as
// the C library does (nonos_musl network/lookup_name.c): NXDOMAIN and
// NAME_INVALID are EAI_NONAME, TIMEOUT, SERVFAIL 8 and NO_LEASE are
// EAI_AGAIN, and any other code is EAI_FAIL. The error is the one std on
// Linux makes of a getaddrinfo failure (cvt_gai): Uncategorized, in the
// words of gai_strerror of glibc. A program reads it as it reads a lookup
// that failed on Linux.

use crate::io::{self, ErrorKind::Uncategorized};

/// `EAI_NONAME`.
const NONAME: &str = "failed to lookup address information: Name or service not known";
/// `EAI_AGAIN`.
const AGAIN: &str = "failed to lookup address information: Temporary failure in name resolution";
/// `EAI_FAIL`.
const FAIL: &str =
    "failed to lookup address information: Non-recoverable failure in name resolution";

/// The getaddrinfo error of a net.dns status.
pub(crate) fn dns_error(status: u16) -> io::Error {
    let words = match status {
        7 | 9 => NONAME,
        6 | 8 | 11 => AGAIN,
        _ => FAIL,
    };
    io::Error::new(Uncategorized, words)
}

/// A lookup net.dns never answered, as it is not registered or the call
/// failed, is `EAI_AGAIN`: it may be answered later.
pub(crate) fn reached<T>(asked: io::Result<T>) -> io::Result<T> {
    asked.map_err(|_| io::Error::new(Uncategorized, AGAIN))
}
