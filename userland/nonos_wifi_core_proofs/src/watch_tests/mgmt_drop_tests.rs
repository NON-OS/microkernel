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
//! Naming the machine's audio when it cannot play.
//! A management frame the link must not act on: before association, not
//! a management frame, carrying an HT Control field, from or for anyone
//! but this BSS and this station, or protected on a link without
//! protection. Each is dropped, and a deauthentication that would end the
//! link in the clear ends nothing.

use super::frames::{mgmt, mgmt_from, DEAUTH};
use super::sim::{joined, AP, STA};
use nonos_wifi_core::station::{LinkStation, MgmtDrop, MgmtRx};

const OTHER: [u8; 6] = [0x02, 0, 0, 0, 0, 0x77];

fn dropped(s: &mut LinkStation, f: &[u8]) -> MgmtDrop {
    match s.receive_mgmt(f, false) {
        MgmtRx::Dropped(why) => why,
        _ => panic!("a frame that should be dropped was acted on"),
    }
}

#[test]
fn the_clear_deauthentication_used_here_ends_the_link() {
    let mut s = joined(false);
    assert!(matches!(s.receive_mgmt(&mgmt(DEAUTH, STA, &[3, 0]), false), MgmtRx::Left(3)));
}

#[test]
fn a_deauthentication_the_link_must_not_act_on_is_dropped() {
    let deauth = mgmt(DEAUTH, STA, &[3, 0]);
    let mut before = LinkStation::new(STA);
    assert_eq!(dropped(&mut before, &deauth), MgmtDrop::NotAssociated);
    let mut s = joined(false);
    let mut as_data = deauth.clone();
    as_data[0] |= 0x08;
    assert_eq!(dropped(&mut s, &as_data), MgmtDrop::Malformed, "a data frame");
    let mut ordered = deauth.clone();
    ordered[1] |= 0x80;
    assert_eq!(dropped(&mut s, &ordered), MgmtDrop::Malformed, "the Order bit");
    let mut by_other = mgmt_from(OTHER, DEAUTH, STA, &[3, 0]);
    by_other[16..22].copy_from_slice(&AP);
    assert_eq!(dropped(&mut s, &by_other), MgmtDrop::NotOurs, "another transmitter");
    let mut other_bss = deauth.clone();
    other_bss[16..22].copy_from_slice(&OTHER);
    assert_eq!(dropped(&mut s, &other_bss), MgmtDrop::NotOurs, "another BSSID");
    assert_eq!(dropped(&mut s, &mgmt(DEAUTH, OTHER, &[3, 0])), MgmtDrop::NotOurs, "for another");
    let mut sealed = deauth.clone();
    sealed[1] |= 0x40;
    assert_eq!(dropped(&mut s, &sealed), MgmtDrop::NotHandled, "protected, no protection");
    assert!(s.is_associated());
}
