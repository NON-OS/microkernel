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

//! Any caller, listing and number through two of the kernel's gates, mounted
//! by path as the kernel builds them: MkAppLaunch runs a listing for no one
//! only from a free launcher and as a served run only for a capsule that
//! owns it, and the ACPI calls only the owner may make are exactly its list.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/app_launch_rule.rs"]
mod app_launch_rule;
#[path = "../../../../src/syscall/microkernel/acpi/owner_gate.rs"]
mod owner_gate;

use app_launch_rule::Launch;

const LISTINGS: [(&str, &str); 4] =
    [("chat", "simplex"), ("chat", "mail"), ("files", "mail"), ("note", "pad")];

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<3>() else { return };
    let owns = |c: &str| match c {
        "chat" => h[0] & 1 != 0,
        "files" => h[0] & 2 != 0,
        _ => h[0] & 4 != 0,
    };
    let listing = ["simplex", "mail", "pad", "none"][usize::from(h[1]) % 4];
    let got = app_launch_rule::admit_launch(h[0] & 8 != 0, owns, listing, &LISTINGS);
    let served = LISTINGS.iter().any(|&(c, l)| owns(c) && l == listing);
    let want = if h[0] & 8 != 0 {
        Launch::Free
    } else if served {
        Launch::Served
    } else {
        Launch::Refused
    };
    assert_eq!(got, want);
    let pick = owner_gate::OWNER_ONLY[usize::from(h[2]) % owner_gate::OWNER_ONLY.len()];
    let tag = u64::from(u32::from_le_bytes(pick));
    assert!(owner_gate::owner_only(tag));
    let nr = u64::from_le_bytes(core::array::from_fn(|j| *b.get(j).unwrap_or(&0)));
    let listed = owner_gate::OWNER_ONLY.iter().any(|t| u64::from(u32::from_le_bytes(*t)) == nr);
    assert_eq!(owner_gate::owner_only(nr), listed);
});
