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
//! A list of saved networks opened to join one is cleared as it drops: none
//! of its passphrases stays where it was held.

use core::mem::{size_of, MaybeUninit};

use super::list::SavedList;

const PASSES: [&[u8]; 2] = [b"first passphrase", b"second passphrase"];

#[test]
fn a_dropped_saved_list_keeps_none_of_its_passphrases() {
    let mut slot = MaybeUninit::new(SavedList::new());
    let list = slot.as_mut_ptr();
    // SAFETY: `slot` holds an initialised list until it is dropped in place
    // here, once; its storage stays valid after, and every byte of it was
    // written, so it is read back as plain bytes.
    let left = unsafe {
        assert!((*list).put(b"home", PASSES[0]));
        assert!((*list).put(b"work", PASSES[1]));
        assert_eq!((*list).passphrase(1), PASSES[1], "the list held them");
        core::ptr::drop_in_place(list);
        core::slice::from_raw_parts(slot.as_ptr().cast::<u8>(), size_of::<SavedList>()).to_vec()
    };
    for pass in PASSES {
        assert!(
            !left.windows(pass.len()).any(|w| w == pass),
            "{} is still in the dropped list",
            String::from_utf8_lossy(pass)
        );
    }
}
