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

//! Check a keyed clone and inspect its retained storage after drop.

use core::mem::MaybeUninit;
use core::ptr::{addr_of, drop_in_place};

use super::HmacSha512;
use crate::sha512::wipe_test::is_clear;

#[test]
fn a_dropped_clone_of_a_keyed_mac_holds_no_pad() {
    let key = [0x5a; 129];
    let keyed = HmacSha512::new(&key);
    let mut updated = keyed.clone();
    updated.update(b"mnemonic");
    let mut storage = MaybeUninit::new(updated);
    let clone = storage.as_mut_ptr();
    // SAFETY: the initialized clone occupies aligned storage for both reads.
    // Drop runs once and leaves the plain-data fields readable through their
    // raw pointers. The backing storage does not drop the value again.
    unsafe {
        assert_ne!(addr_of!((*clone).opad).read_volatile(), [0; 128]);
        assert!(!is_clear(addr_of!((*clone).inner)));
        drop_in_place(clone);
        assert_eq!(addr_of!((*clone).opad).read_volatile(), [0; 128]);
        assert!(is_clear(addr_of!((*clone).inner)));
    }
    let mut mac = keyed.clone();
    mac.update(b"u");
    assert_eq!(mac.finalize(), crate::hmac_sha512(&key, b"u"));
}
