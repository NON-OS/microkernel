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

//! What `nslookup` says when a name gets no address: the reason net.dns gave,
//! in plain words. Kept to bytes so the host proofs read the lines unchanged.

/// No name lookup service on this boot.
pub const NO_LOOKUP: &[u8] = b"nslookup: names cannot be looked up on this boot";

/// No IPv4 address for the name: a name with only an IPv6 address ends here
/// too.
const NO_IPV4: &[u8] = b"nslookup: no IPv4 address was found for that name. \
This system uses IPv4; IPv6 isn't supported yet.";

/// The line for a lookup net.dns answered with `code`, or that went
/// unanswered (`None`).
pub fn failed(code: Option<u16>) -> &'static [u8] {
    match code {
        None => b"nslookup: the name service did not answer",
        Some(6) => b"nslookup: the network's name server did not answer",
        Some(9) => b"nslookup: that is not a name that can be looked up",
        Some(10) => NO_IPV4,
        Some(11) => b"nslookup: this computer has no network address yet, so nothing was asked",
        Some(12) => b"nslookup: names are looked up only on the Direct network",
        Some(_) => b"nslookup: the name could not be looked up",
    }
}
