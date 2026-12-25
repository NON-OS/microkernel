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

//! What a DISCOVER and a REQUEST tell the network about this machine: the
//! hardware address the frame carries anyway, and nothing else. No host
//! name (12), vendor class (60), client identifier (61), client FQDN (81)
//! or user class (77) is sent, and the server name and boot file fields
//! stay empty, so the lease names no person and no build.

use crate::dhcp::{build_request, Message, DHCPDISCOVER, DHCPREQUEST};

const MAC: [u8; 6] = [0x52, 0x54, 0x00, 0x12, 0x34, 0x56];
/* BOOTP's fixed region: op .. chaddr, then sname (64) and file (128). */
const SNAME: core::ops::Range<usize> = 44..108;
const FILE: core::ops::Range<usize> = 108..236;
const OPTIONS: usize = 240;

/// Each option of a built message: its code and its value.
fn options(m: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let (mut out, mut i) = (Vec::new(), OPTIONS);
    while i < m.len() && m[i] != 0xFF {
        let (code, len) = (m[i], usize::from(m[i + 1]));
        out.push((code, m[i + 2..i + 2 + len].to_vec()));
        i += 2 + len;
    }
    out
}

#[test]
fn a_discover_and_a_request_name_nothing_of_the_machine() {
    let msg = Message::new_request(&MAC, 0x1234_5678);
    for (kind, ip, server) in
        [(DHCPDISCOVER, None, None), (DHCPREQUEST, Some([10, 0, 2, 15]), Some([10, 0, 2, 2]))]
    {
        let mut out = [0u8; 576];
        let n = build_request(&msg, kind, ip, server, &mut out).expect("built");
        let m = &out[..n];
        assert!(m[SNAME].iter().chain(&m[FILE]).all(|&b| b == 0), "a name in sname or file");
        let codes: Vec<u8> = options(m).iter().map(|o| o.0).collect();
        let want: Vec<u8> = match kind {
            DHCPDISCOVER => vec![53, 55],
            _ => vec![53, 50, 54, 55],
        };
        assert_eq!(codes, want, "only the options a lease needs");
        let asked = options(m).into_iter().find(|o| o.0 == 55).unwrap().1;
        assert_eq!(asked, [1, 3, 6], "mask, router and DNS asked for, nothing else");
    }
}
