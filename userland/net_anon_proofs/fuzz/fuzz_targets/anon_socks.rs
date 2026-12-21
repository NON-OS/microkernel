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

//! The SOCKS front of net.anon (RFC 1928 and 1929), compiled from the
//! capsule by net_anon_proofs. A greeting, a username and password and a
//! CONNECT request each take no more bytes than they were given, read back
//! as the bytes they came from, and while any part of one has yet to arrive
//! read as incomplete, never as refused or as something else.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_anon_proofs::auth_wire::user_pass;
use net_anon_proofs::request::connect;
use net_anon_proofs::wire::greeting;

/// Every prefix shorter than `used` is still incomplete.
fn incomplete_before<T>(buf: &[u8], used: usize, read: impl Fn(&[u8]) -> Option<T>) {
    for cut in 0..used {
        assert!(read(&buf[..cut]).is_none(), "{cut} of {used} bytes read as whole");
    }
}

fuzz_target!(|data: &[u8]| {
    if let Some(Ok(g)) = greeting(data) {
        assert!(g.used <= data.len() && g.used == 2 + usize::from(data[1]));
        incomplete_before(data, g.used, greeting);
    }
    if let Some(Ok((tag, used))) = user_pass(data) {
        assert!(used <= data.len(), "past the bytes given");
        assert_eq!(tag[..], data[1..used], "a tag that is not what was sent");
        incomplete_before(data, used, user_pass);
    }
    if let Some(Ok((host, port, used))) = connect(data) {
        assert!(used <= data.len() && !host.is_empty(), "past the bytes given, or no host");
        assert_eq!(port, u16::from_be_bytes([data[used - 2], data[used - 1]]), "another port");
        if data[3] == 3 {
            assert_eq!(host[..], data[5..used - 2], "a name that is not what was sent");
        }
        incomplete_before(data, used, connect);
    }
});
