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

//! A device pulled out reads all ones, GET_LINK's bit 0 among them: the
//! bring-up line, the link line and the link status reply take it as down.

use crate::constants::cmd::{link_up, LINK_GONE, LINK_UP};
use crate::report;

#[test]
fn all_ones_is_down_and_only_a_present_bit_is_up() {
    assert!(!link_up(LINK_GONE));
    assert!(link_up(LINK_UP) && link_up((10_000 << 16) | LINK_UP));
    assert!(!link_up(0) && !link_up(10_000 << 16));
}

#[test]
fn a_device_gone_is_down_in_the_bring_up_line_and_the_link_reply() {
    report::up(LINK_GONE);
    assert!(nonos_libc::logged().iter().any(|l| l.starts_with("driver.vmxnet3: up, link down")));
    assert!(!report::link(LINK_GONE), "what OP_LINK_STATUS answers");
    assert!(report::link((10_000 << 16) | LINK_UP));
}
