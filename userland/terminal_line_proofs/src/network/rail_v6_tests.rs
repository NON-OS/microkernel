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
//! The rail's IPv6 row on a system with no v6 stack: words, not the dash a
//! figure not come yet is drawn as.

const RAIL_ADDR: &str = include_str!("../../../capsule_terminal/src/paint/rail_addr.rs");
const RAIL_NET: &str = include_str!("../../../capsule_terminal/src/rail/net.rs");

#[test]
fn the_ipv6_row_says_ipv4_only() {
    assert!(RAIL_ADDR.contains("pub const IPV4_ONLY: &str = \"IPv4 only\";"));
    assert!(RAIL_ADDR
        .contains("if ip.value().is_none() && ip != Metric::Unknown {\n        return IPV4_ONLY;"));
    assert!(RAIL_NET.contains("ipv6: Metric::Unsupported,"), "the rail has no v6 to show");
}
