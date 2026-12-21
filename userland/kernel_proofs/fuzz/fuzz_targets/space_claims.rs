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

//! Any run of claims and releases on the kernel's address-space lock slots,
//! mounted by path as the kernel builds them: every caller of one space
//! gets that space's slot, two spaces with callers never share one, and a
//! claim is refused only when every slot is held by another space.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/memory/space_claims.rs"]
mod space_claims;

const N: usize = 4;

fuzz_target!(|data: &[u8]| {
    let mut claims = space_claims::Claims::<N>::new();
    let mut held: Vec<(u32, usize)> = Vec::new();
    for &b in data.iter().take(1024) {
        if b & 0x80 != 0 && !held.is_empty() {
            let (_, slot) = held.remove(usize::from(b & 0x7f) % held.len());
            claims.release(slot);
            continue;
        }
        let asid = u32::from(b & 7);
        match claims.claim(asid) {
            Some(slot) => {
                assert!(slot < N);
                for &(a, s) in &held {
                    assert_eq!(a == asid, s == slot, "one space, one slot; two spaces, two slots");
                }
                held.push((asid, slot));
            }
            None => {
                let mut busy = [false; N];
                for &(a, s) in &held {
                    assert_ne!(a, asid, "a space with callers always gets its own slot");
                    busy[s] = true;
                }
                assert!(busy.iter().all(|&b| b), "refused only when every slot is had");
            }
        }
    }
});
