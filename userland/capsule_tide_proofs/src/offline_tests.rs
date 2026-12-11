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
//! engine.tide never opens a network path (PV1, PV2): its signed manifest
//! holds no Network right and names no network service among the peers
//! the kernel lets it send to, so a send to one is refused by the kernel.

const MANIFEST: &str = include_str!("../../capsule_tide/Capsule.mk");

/// Capability::Network, src/capabilities/types/defs.rs.
const NETWORK: u64 = 1 << 2;

fn value(key: &str) -> &'static str {
    let line = MANIFEST.lines().find(|l| l.starts_with(key)).unwrap_or_else(|| panic!("{key}"));
    line.split(":=").nth(1).unwrap().trim()
}

fn caps(key: &str) -> u64 {
    u64::from_str_radix(value(key).trim_start_matches("0x"), 16).unwrap()
}

#[test]
fn engine_tide_holds_no_network_right() {
    let all = caps("CAPSULE_REQUIRED_CAPS") | caps("CAPSULE_OPTIONAL_CAPS");
    assert_eq!(all & NETWORK, 0, "{all:#x}");
}

#[test]
fn engine_tide_may_send_to_no_network_service() {
    let peers: Vec<&str> = value("CAPSULE_IPC_PEERS").split_whitespace().collect();
    assert!(!peers.is_empty(), "the list is read");
    for p in peers {
        // The network services, every network driver, and any wildcard
        // that could cover one.
        let root = p.split('.').next().unwrap();
        let wide = p.contains('*');
        assert!(root != "net" && root != "driver" && !wide, "{p} is a network path");
    }
}
