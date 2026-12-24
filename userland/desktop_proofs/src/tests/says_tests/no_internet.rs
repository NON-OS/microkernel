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

//! A network that gives an address but leads nowhere, or puts a sign-in page
//! in front of every site, is said on the bar as connected but with no
//! internet, from net.core's judgment of the lookups apps asked. The bar
//! asks only net.core, and opens nothing for the person.

use crate::battery_text::{
    net_spoken, tip, Ac, BarIcon, Battery, TimeLeft, NET_NO_INTERNET, NET_ONLINE, SPOKEN_MAX,
};
use crate::reach_reply::{says_no_internet, HDR_LEN, MAGIC, NO_INTERNET, OP_REACH};

fn reply(magic: u32, op: u16, errno: u16, byte: u8) -> [u8; HDR_LEN + 1] {
    let mut rx = [0u8; HDR_LEN + 1];
    rx[0..4].copy_from_slice(&magic.to_le_bytes());
    rx[6..8].copy_from_slice(&op.to_le_bytes());
    rx[8..10].copy_from_slice(&errno.to_le_bytes());
    rx[HDR_LEN] = byte;
    rx
}

/*
 * The bar said "Network: connected" for a network with no way out, or a
 * sign-in page in front of every site. It now says there is no internet.
 */
#[test]
fn a_network_that_leads_nowhere_is_said_as_connected_but_no_internet() {
    assert_eq!(NET_NO_INTERNET, b"Network: connected, but no internet");
    assert_eq!(net_spoken(true, true), NET_NO_INTERNET);
    assert_eq!(net_spoken(true, false), NET_ONLINE);
    assert!(NET_NO_INTERNET.len() <= SPOKEN_MAX && NET_NO_INTERNET.is_ascii());
    let mut buf = [0u8; SPOKEN_MAX];
    let n = tip(BarIcon::Net, (true, true), (Battery::None, Ac::Unknown, TimeLeft::Idle), &mut buf);
    assert_eq!(&buf[..n], NET_NO_INTERNET, "the tooltip over the icon says it too");
}

#[test]
fn only_net_cores_answer_of_no_internet_reads_as_none() {
    assert!(says_no_internet(&reply(MAGIC, OP_REACH, 0, NO_INTERNET)));
    for (rx, why) in [
        (reply(MAGIC, OP_REACH, 0, 1), "out"),
        (reply(MAGIC, OP_REACH, 0, 0), "not yet known"),
        (reply(MAGIC, OP_REACH, 3, NO_INTERNET), "an error"),
        (reply(MAGIC, 3, 0, NO_INTERNET), "another op"),
        (reply(0, OP_REACH, 0, NO_INTERNET), "another magic"),
    ] {
        assert!(!says_no_internet(&rx), "{why}");
    }
    assert!(!says_no_internet(&reply(MAGIC, OP_REACH, 0, NO_INTERNET)[..HDR_LEN]), "no byte");
}

fn shell(rel: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../capsule_desktop_shell/src")
        .join(rel);
    std::fs::read_to_string(&path).expect(rel)
}

// The bar asks net.core on this computer, once a lease is bound, and opens
// nothing: no browser and no page is pushed in front of the person.
#[test]
fn the_bar_asks_only_net_core_and_opens_nothing() {
    let ask = shell("state/indicators/net_reach.rs");
    assert!(ask.contains("const SERVICE: &[u8] = b\"net.dhcp.client\";"));
    assert_eq!(ask.matches("ipc_call(").count(), 1);
    let tick = shell("server/runner/refresh_clock.rs");
    assert!(tick.contains("ctx.readings.net_no_internet = net_now && net_reach::no_internet();"));
    for (name, src) in
        [("net_reach", &ask), ("reach_reply", &shell("state/indicators/reach_reply.rs"))]
    {
        for word in ["spawn", "browser", "launch", "connect(", "udp", "tcp"] {
            assert!(!src.contains(word), "{name} has {word}");
        }
    }
    let tick_code: String = tick.lines().filter(|l| l.contains("no_internet")).collect();
    for word in ["spawn", "browser", "launch", "toast"] {
        assert!(!tick_code.contains(word), "the tick does {word} on no internet");
    }
}
