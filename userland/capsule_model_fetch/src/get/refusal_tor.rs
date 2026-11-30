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

//! The refusals for a Tor that is not up: not within the wait, or unavailable
//! for a reason net.anon gives.

use alloc::string::String;

use super::Refusal;
use crate::exit::TOR_NOT_UP;

impl Refusal {
    /* Tor did not come up in the time a download waits for it. */
    pub fn tor_not_up() -> Refusal {
        let said = String::from(
            "Tor did not build a circuit within 3 minutes; try again, or download direct with \
             `qwen get --direct` (the mirror sees this machine's address)",
        );
        Refusal { status: TOR_NOT_UP, said }
    }

    /* net.anon says Tor is unavailable (capsule_net_anon availability_rule.rs, Why). */
    pub fn tor_unavailable(why: u8) -> Refusal {
        let because = match why {
            1 => "this machine has no network",
            2 => "no directory authority answered",
            3 => "the directory it was served could not be verified",
            4 => "the network requires a newer version of NONOS",
            5 => "no guard relay could be reached",
            6 => "its directory has expired and no newer one could be fetched",
            7 => "no path through its relays can be drawn",
            _ => "for a reason this fetcher does not know",
        };
        let said = alloc::format!(
            "Tor is unavailable: {because}; try again later, or download direct with \
             `qwen get --direct` (the mirror sees this machine's address)"
        );
        Refusal { status: TOR_NOT_UP, said }
    }
}
