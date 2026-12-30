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

use nonos_policy_proto::Field;

use crate::settings::schema::rows::{Block, Live, Pill, Row};

/// Who may reach the network, and through what, as the page says it.
pub const APPS_NOTE: &str = "Every app that is turned on can use the network. Each one goes out through the network shown beside it, whatever the default. Enter on the first row puts every app back on the default.";

/// The status block's note. IPv6 is said in words, so a network that offers
/// it is not taken for one this device is on.
pub const STATUS_NOTE: &str = "Where this device stands with the DHCP client. \
This system uses IPv4; IPv6 isn't supported yet.";

/// The default network's note, ending with what each route reaches: a
/// .onion name only over Tor, as a guest's stream is refused on Nym
/// (capsule_linux routed/onion.rs).
pub const DEFAULT_NOTE: &str =
    "What the browser starts on and Qwen downloads take. A route never falls back. \
Tor reaches .onion names too; Nym reaches none, so a SimpleX server on .onion needs Tor.";

pub const NETWORK: &[Block] = &[
    Block {
        title: "Default network",
        note: Some(DEFAULT_NOTE),
        pill: Pill::None,
        rows: &[
            Row::Field(Field::NetworkRoute),
            Row::Live("Nym cover", Live::NymCover),
            Row::Live("Clock", Live::Clock),
        ],
    },
    Block {
        title: "Each app's network",
        note: Some(APPS_NOTE),
        pill: Pill::None,
        rows: &[Row::Field(Field::AppRoutes), Row::AppRoutes],
    },
    Block {
        title: "Network status",
        note: Some(STATUS_NOTE),
        pill: Pill::Net,
        rows: &[
            Row::Live("Connection", Live::LinkState),
            Row::Live("IP address", Live::IpAddress),
            Row::Live("Gateway", Live::Gateway),
            Row::Live("DNS", Live::Dns),
            Row::Station,
        ],
    },
    Block {
        title: "Interfaces",
        note: None,
        pill: Pill::None,
        rows: &[Row::Live("Wireless adapter", Live::Adapter)],
    },
];
