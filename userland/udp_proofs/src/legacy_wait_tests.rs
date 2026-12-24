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
//! net.ntp asks no time server on an anonymous network, or before it has
//! The split stack's capsules wait for the one below them before they serve,
//! and with no network card net.l2 never comes up. Each waited by yielding
//! between tries, which kept every one of them runnable for the whole boot.
//! Each now parks between tries.

const MAINS: [(&str, &str); 6] = [
    ("net.l2", include_str!("../../capsule_net_l2/src/main.rs")),
    ("net.ip", include_str!("../../capsule_net_ip/src/main.rs")),
    ("net.udp", include_str!("../../capsule_net_udp/src/main.rs")),
    ("net.dhcp", include_str!("../../capsule_net_dhcp/src/main.rs")),
    ("net.tcp", include_str!("../../capsule_net_tcp/src/main.rs")),
    ("net.dns", include_str!("../../capsule_net_dns/src/main.rs")),
];

#[test]
fn no_split_stack_capsule_yields_while_it_waits_to_start() {
    for (name, src) in MAINS {
        assert!(!src.contains("mk_yield"), "{name} yields while it waits");
        assert!(src.contains("let _ = mk_idle_ms(RETRY_MS);"), "{name} parks between tries");
        assert!(src.contains("const RETRY_MS: u64 = 250;"), "{name}");
    }
}
