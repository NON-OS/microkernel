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

//! The calls of each raw capsule, held against its manifest.

use super::scan::calls;
use super::{granted, CAPSULES, DEBUG, GATES};

#[test]
fn a_raw_capsule_asks_for_every_bit_its_calls_need() {
    for capsule in CAPSULES {
        let (have, used) = (granted(capsule), calls(capsule));
        assert!(used.len() >= 5, "{capsule}: {used:?} read");
        for call in &used {
            let need = GATES.iter().find(|(name, _)| name == call).map(|(_, bits)| *bits);
            let need =
                need.unwrap_or_else(|| panic!("{capsule} calls {call}, which GATES does not know"));
            assert_eq!(
                have & need,
                need,
                "{capsule} calls {call} and its manifest ({have:#x}) lacks {need:#x}"
            );
        }
    }
}

#[test]
fn a_call_outside_the_manifest_is_caught() {
    // net.raw as it first booted: IPC|Memory and the raw bits, no Debug,
    // which its debug_line needs.
    let first = 0xC000_0000_0018u64;
    assert_ne!(first & DEBUG, DEBUG);
    assert!(calls("../capsule_net_raw").iter().any(|c| c == "debug_line"));
}
