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

//! The range itself, the ends of the 64-bit space, and revoking a grant.

mod vram_model;

use nonos_amdgpu::vram::{Owner, Vram, VramError, PAGE};
use vram_model::card::Card;

#[test]
fn a_bad_range_is_refused_by_name() {
    let mut card = Card::dirty(0, 4);
    assert_eq!(Vram::<4>::new(0, 0, &mut card).err(), Some(VramError::ZeroSize));
    assert_eq!(Vram::<4>::new(1, PAGE, &mut card).err(), Some(VramError::Misaligned { value: 1 }));
    assert_eq!(Vram::<4>::new(0, PAGE + 8, &mut card).err(), Some(VramError::Misaligned { value: PAGE + 8 }));
    let top = u64::MAX - (PAGE - 1);
    assert_eq!(Vram::<4>::new(top, 2 * PAGE, &mut card).err(), Some(VramError::RangeOverflow));
}

#[test]
fn a_range_that_will_not_clear_is_never_managed() {
    let mut card = Card::dirty(0, 4);
    card.fail = true;
    assert_eq!(Vram::<4>::new(0, 4 * PAGE, &mut card).err(), Some(VramError::ClearFailed { offset: 0, size: 4 * PAGE }));
    assert!(card.pages.iter().all(|p| *p == 0xEE), "nothing was handed out");
}

#[test]
fn requests_at_the_top_of_the_address_space_do_not_wrap() {
    struct Nothing;
    impl nonos_amdgpu::vram::Clear for Nothing {
        fn clear(&mut self, _: u64, _: u64) -> Result<(), nonos_amdgpu::vram::ClearFault> {
            Ok(())
        }
    }
    // The range ends one page below 2^64, as high as a range can end.
    let base = u64::MAX - 17 * PAGE + 1;
    let mut v = Vram::<4>::new(base, 16 * PAGE, &mut Nothing).expect("range at the top");
    let a = v.alloc(Owner(1), 4 * PAGE, PAGE).expect("fits");
    assert_eq!(a.end(), base + 4 * PAGE);
    let huge = u64::MAX - (PAGE - 1);
    assert_eq!(v.alloc(Owner(1), huge, PAGE), Err(VramError::OutOfMemory { size: huge }));
    assert_eq!(v.alloc(Owner(1), PAGE, 1 << 63), Err(VramError::OutOfMemory { size: PAGE }));
    assert_eq!(v.alloc(Owner(1), 12 * PAGE, PAGE).map(|a| a.end()), Ok(base + 16 * PAGE));
}

#[test]
fn revoking_a_grant_frees_and_zeroes_all_it_held() {
    let mut card = Card::dirty(0, 8);
    let mut v = Vram::<8>::new(0, 8 * PAGE, &mut card).expect("range");
    for owner in [1, 2, 1, 2, 1] {
        let a = v.alloc(Owner(owner), PAGE, PAGE).expect("room");
        card.write(a.offset, a.size, owner as u8);
    }
    assert_eq!(v.release(Owner(1), &mut card), Ok(3));
    assert_eq!(v.held_by(Owner(1)), 0);
    assert_eq!(v.held_by(Owner(2)), 2 * PAGE);
    assert_eq!(card.pages, vec![0, 2, 0, 2, 0, 0, 0, 0]);
    card.fail = true;
    assert_eq!(v.release(Owner(2), &mut card), Err(VramError::ClearFailed { offset: PAGE, size: PAGE }));
    assert_eq!(v.held_by(Owner(2)), 2 * PAGE, "a region that would not clear stays held");
}
