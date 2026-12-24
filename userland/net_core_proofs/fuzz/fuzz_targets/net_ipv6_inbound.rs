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

//! Any bytes as a frame net.core's card receives, as they came and as the
//! body of an IPv6 frame to the card: the stack never panics on them, takes
//! each in the poll it arrives, holds no IPv6 address after, and sends
//! nothing in IPv6 nor anything but its own DHCP client's.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_core_proofs::dhcp::inbound::{as_ipv6, take};

fuzz_target!(|data: &[u8]| {
    let t = take(&[data.to_vec(), as_ipv6(data)], 2);
    assert_eq!((t.sent_v6, t.sent_other, t.left, t.holds_v6), (0, 0, 0, false), "{t:?}");
});
