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

//! Check the bytes of a dropped hash clone without borrowing the dropped value.

use core::mem::MaybeUninit;
use core::ptr::{addr_of, drop_in_place};

use super::Sha512;

/// Read only initialized fields from a live or retained dropped allocation.
///
/// # Safety
/// The pointer must be aligned and point to retained storage initialized by
/// a SHA-512 value. Every field must still contain initialized plain data.
pub(crate) unsafe fn is_clear(hash: *const Sha512) -> bool {
    // SAFETY: the caller keeps the initialized fields readable and aligned;
    // these raw field reads borrow neither the hasher nor its fields.
    unsafe {
        addr_of!((*hash).state).read_volatile() == [0; 8]
            && addr_of!((*hash).buffer).read_volatile() == [0; 128]
            && addr_of!((*hash).buffer_len).read_volatile() == 0
            && addr_of!((*hash).bit_len).read_volatile() == 0
    }
}

#[test]
fn a_dropped_clone_holds_no_absorbed_byte() {
    let mut hash = Sha512::new();
    hash.update(&[0x5a; 200]);
    let mut storage = MaybeUninit::new(hash.clone());
    let clone = storage.as_mut_ptr();
    // SAFETY: storage contains the initialized clone, is aligned and lives
    // through both raw field reads. It will not drop its contents again.
    unsafe {
        assert!(!is_clear(clone));
        drop_in_place(clone);
        assert!(is_clear(clone));
        assert!(!is_clear(&raw const hash));
    }
}
