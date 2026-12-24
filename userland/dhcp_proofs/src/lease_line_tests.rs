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

//! The "[DHCP] lease" line byte for byte: what the lease holds, and never
//! an address of it.

use crate::lease_line::{lease_line, LINE_MAX};

fn line(prefix: u8, gateway: bool, server: bool) -> String {
    let (buf, len) = lease_line(prefix, gateway, server);
    String::from_utf8(buf[..len].to_vec()).unwrap()
}

#[test]
fn qemus_user_net_lease_reads_as_the_lead_expects() {
    assert_eq!(line(24, true, true), "[DHCP] lease /24, with a gateway, from a named server\n");
}

#[test]
fn an_address_the_server_left_out_is_said_as_missing() {
    assert_eq!(
        line(16, false, false),
        "[DHCP] lease /16, with no gateway, from an unnamed server\n"
    );
}

#[test]
fn every_prefix_reads_back_and_no_line_holds_an_address() {
    for prefix in 0..=32u8 {
        for (gateway, server) in [(false, false), (false, true), (true, false), (true, true)] {
            let got = line(prefix, gateway, server);
            let rest = got.strip_prefix("[DHCP] lease /").unwrap();
            let bits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            assert_eq!(bits.parse::<u8>().unwrap(), prefix, "{got}");
            assert!(!got.contains('.'), "an address in {got}");
            assert!(got.len() <= LINE_MAX, "{got}");
        }
    }
}

#[test]
fn the_longest_line_fits_whole_with_its_newline() {
    let got = line(32, false, false);
    assert_eq!(got.len(), LINE_MAX);
    assert!(got.ends_with('\n'));
}
