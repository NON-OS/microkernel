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

//! The Privacy page's list of what this machine sent says what each
//! destination is in plain words before its address: this network's
//! router or name server, a request for an address, every machine on the
//! network, the Nym directory, or a machine on this network or outside it.
//! Before, it showed only "1.2.3.4 port 443, TCP".

use nonos_sent_ledger::flow::{By, Dest, Proto};
use nonos_sent_ledger::ledger::Entry;
use settings_screen_proofs::settings::ui::sent_rows::named;
use settings_screen_proofs::settings::ui::sent_what::{what, NYM_DIRECTORY};
use settings_screen_proofs::settings::ui::valbuf::CAP;
use settings_screen_proofs::wifi::Lease;

const HOME: Lease =
    Lease { ip: [192, 168, 1, 20], prefix: 24, gw: [192, 168, 1, 1], dns: [192, 168, 1, 1] };

fn to(proto: Proto, addr: [u8; 4], port: u16) -> Dest {
    Dest { proto, addr, port }
}

#[test]
fn each_destination_is_named_by_what_it_is() {
    let l = Some(&HOME);
    assert_eq!(what(&to(Proto::Arp, HOME.gw, 0), l), "Finding this network's router");
    assert_eq!(what(&to(Proto::Arp, [192, 168, 1, 9], 0), l), "Finding a machine on this network");
    assert_eq!(what(&to(Proto::Udp, [255; 4], 67), l), "Asking this network for an address");
    assert_eq!(what(&to(Proto::Udp, [255; 4], 68), l), "Every machine on this network");
    assert_eq!(what(&to(Proto::Udp, [224, 0, 0, 22], 0), l), "Every machine on this network");
    assert_eq!(what(&to(Proto::Udp, HOME.dns, 53), l), "This network's name server");
    assert_eq!(what(&to(Proto::Tcp, HOME.gw, 80), l), "This network's router");
    assert_eq!(what(&to(Proto::Tcp, NYM_DIRECTORY, 443), l), "The Nym directory");
    assert_eq!(what(&to(Proto::Tcp, [10, 0, 0, 5], 22), l), "A machine on this network");
    assert_eq!(what(&to(Proto::Tcp, [93, 184, 216, 34], 443), l), "A machine outside this network");
    assert_eq!(
        what(&to(Proto::Ether(0x86dd), [0; 4], 0), l),
        "Another kind of frame on this network"
    );
}

// With no lease read, nothing is named the router or name server: only
// what the address and port say alone.
#[test]
fn with_no_lease_no_router_is_claimed() {
    assert_eq!(what(&to(Proto::Tcp, HOME.gw, 80), None), "A machine on this network");
    assert_eq!(what(&to(Proto::Udp, HOME.dns, 53), None), "A machine on this network");
    assert_eq!(what(&to(Proto::Arp, HOME.gw, 0), None), "Finding a machine on this network");
}

#[test]
fn the_row_says_what_then_where_and_fits() {
    let e = Entry {
        by: By::Core,
        dest: to(Proto::Udp, HOME.dns, 53),
        first_ms: 0,
        last_ms: 0,
        frames: 1,
        bytes: 80,
    };
    assert_eq!(
        named(&e, Some(&HOME)).as_str(),
        "This network's name server: 192.168.1.1 port 53, UDP"
    );
    // The longest words with the longest address still fit the row's buffer.
    let longest = Entry { dest: to(Proto::Tcp, [255, 255, 255, 254], 65535), ..e };
    for d in [
        longest.dest,
        to(Proto::Ether(0xffff), [0; 4], 0),
        to(Proto::Ip(255), [100, 100, 100, 100], 0),
    ] {
        let s = named(&Entry { dest: d, ..e }, None);
        assert!(s.as_str().len() < CAP, "{}", s.as_str());
    }
}

#[test]
fn the_words_are_plain() {
    let l = Some(&HOME);
    let all = [
        to(Proto::Arp, HOME.gw, 0),
        to(Proto::Udp, [255; 4], 67),
        to(Proto::Udp, [255; 4], 68),
        to(Proto::Udp, HOME.dns, 53),
        to(Proto::Tcp, NYM_DIRECTORY, 443),
        to(Proto::Tcp, [8, 8, 8, 8], 443),
        to(Proto::Ether(1), [0; 4], 0),
    ];
    for d in all {
        let low = what(&d, l).to_lowercase();
        for jargon in ["dhcp", "dns", "arp", "gateway", "multicast", "broadcast", "lease"] {
            assert!(!low.contains(jargon), "{low}: {jargon}");
        }
    }
}

fn source(rel: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::fs::read_to_string(&path).expect(rel)
}

// The Nym directory is named at the one address net.nym reaches it by, and
// the page reads the lease as it opens, from net.core on this computer.
#[test]
fn the_nym_directory_and_the_lease_are_the_ones_in_use() {
    let live = source("capsule_net_nym/src/directory_sync/live.rs");
    let [a, b, c, d] = NYM_DIRECTORY;
    assert!(live.contains(&format!("API_ADDRESSES: &[[u8; 4]] = &[[{a}, {b}, {c}, {d}]];")));
    let section = source("capsule_settings/src/settings/state/set_section.rs");
    let privacy = &section[section.find("if section == Section::Privacy {").unwrap()..];
    let privacy = &privacy[..privacy.find('}').unwrap()];
    assert!(privacy.contains("state.wifi_diag.net = crate::wifi::net_status();"), "{privacy}");
}
