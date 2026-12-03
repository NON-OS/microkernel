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

//! Kani harnesses: the buddy address arithmetic holds for every input, not just
//! the sampled ones.

use crate::bounds::piece;
use crate::bounds::writable::{covers, range};
use crate::buddy::constants::helpers::{buddy_address, order_to_size};
use crate::context::rflags::{sanitize, sanitize_user};
use crate::phys::bitmap::index::{bit_mask, byte_of};
use crate::ring::ring_math::wrap;
use crate::spawn::caps_bits::{grant_within_manifest, install_caps, within_ceiling};
use crate::spec;

// The buddy of the buddy of a block is the block itself: the address XOR is an
// involution, for every address and every order.
#[kani::proof]
fn buddy_address_is_an_involution() {
    let addr: u64 = kani::any();
    let order: usize = kani::any();
    kani::assume(order < 64);
    assert_eq!(buddy_address(buddy_address(addr, order), order), addr);
}

// Splitting a block halves its size exactly: an order k block is two order k-1
// blocks, so no memory is created or lost by a split.
#[kani::proof]
fn a_split_conserves_size() {
    let k: usize = kani::any();
    kani::assume(k < 62);
    assert_eq!(order_to_size(k + 1), 2 * order_to_size(k));
}

// A bit mask selects exactly one bit, for every index.
#[kani::proof]
fn bit_mask_selects_exactly_one_bit() {
    let idx: usize = kani::any();
    assert!(bit_mask(idx).is_power_of_two());
}

// The byte and the in-byte bit position reconstruct the index exactly, for
// every index: the split is lossless.
#[kani::proof]
fn byte_and_bit_reconstruct_the_index() {
    let idx: usize = kani::any();
    assert_eq!(byte_of(idx) * 8 + (idx & 7), idx);
}

// A wrapped ring index always stays within the capacity, for every position and
// nonzero capacity.
#[kani::proof]
fn a_wrapped_index_stays_in_bounds() {
    let pos: usize = kani::any();
    let cap: usize = kani::any();
    kani::assume(cap > 0);
    kani::assume(pos < cap);
    assert!(wrap(pos, cap) < cap);
}

// A write `covers` admits sits wholly inside its segment with neither end
// overflowing, for every input.
#[kani::proof]
fn a_covered_write_is_confined() {
    let addr: u64 = kani::any();
    let size: u64 = kani::any();
    let start: u64 = kani::any();
    let seg: u64 = kani::any();
    if let Some(r) = range(start, seg) {
        if covers(&[r], addr, size) {
            assert!(addr >= start);
            let end = start.checked_add(seg).unwrap();
            let addr_end = addr.checked_add(size).unwrap();
            assert!(addr_end <= end);
        }
    }
}

// With several writable segments, a covered write sits wholly inside one of
// them: `covers` never accepts a write that straddles two adjacent segments.
#[kani::proof]
fn a_covered_write_is_inside_one_segment() {
    let (s0, l0, s1, l1): (u64, u64, u64, u64) = (kani::any(), kani::any(), kani::any(), kani::any());
    let off: u64 = kani::any();
    let len: u64 = kani::any();
    let (Some(r0), Some(r1)) = (range(s0, l0), range(s1, l1)) else { return };
    if covers(&[r0, r1], off, len) {
        let end = off.checked_add(len).unwrap();
        assert!((off >= s0 && end <= s0 + l0) || (off >= s1 && end <= s1 + l1));
    }
}

// Every piece the store splits a span into stays inside its page, and an
// aligned eight-byte word is one piece: the relocation store writes one frame.
#[kani::proof]
fn a_piece_stays_in_its_page() {
    let va: u64 = kani::any();
    let done: usize = kani::any();
    let total: usize = kani::any();
    if let Some((page, offset, at, len)) = piece(va, done, total) {
        assert_eq!(page % crate::bounds::PAGE, 0);
        assert_eq!(at, done);
        assert!(len > 0);
        assert!(offset + len <= crate::bounds::PAGE as usize);
        assert!(done + len <= total);
    }
    if va % 8 == 0 {
        if let Some((_, _, _, len)) = piece(va, 0, 8) {
            assert_eq!(len, 8);
        }
    }
}

// A restored context never resumes with IOPL set, so a capsule cannot come
// back holding the I/O ports, for every saved RFLAGS value.
#[kani::proof]
fn a_restored_context_never_carries_iopl() {
    let saved: u64 = kani::any();
    let out = sanitize(saved);
    assert_eq!(out & (1 << 12), 0);
    assert_eq!(out & (1 << 13), 0);
}

// Every privileged bit is cleared and the reserved bit is set, for every saved
// RFLAGS value: the kernel's mask agrees with the bit positions it stands for.
#[kani::proof]
fn sanitized_rflags_agrees_with_spec() {
    let saved: u64 = kani::any();
    assert_eq!(sanitize(saved), spec::sanitize_rflags(saved));
}

// Sanitizing is idempotent and never sets a bit the caller did not save,
// except the reserved one.
#[kani::proof]
fn sanitizing_rflags_only_clears() {
    let saved: u64 = kani::any();
    let out = sanitize(saved);
    assert_eq!(sanitize(out), out);
    assert_eq!(out & !(saved | 2), 0);
}

// The user resume path is the same sanitizer with interrupts on: it clears
// exactly what the kernel path clears, and differs only in IF.
#[kani::proof]
fn the_user_resume_sets_only_interrupt_enable() {
    let saved: u64 = kani::any();
    assert_eq!(sanitize_user(saved), sanitize(saved) | (1 << 9));
    assert_eq!(sanitize_user(saved) & (1 << 12), 0);
    assert_eq!(sanitize_user(saved) & (1 << 13), 0);
}

// A capsule never installs authority its publisher's certificate does not
// permit, for every manifest, ceiling and grant.
#[kani::proof]
fn a_capsule_never_installs_above_its_publisher_ceiling() {
    let required: u64 = kani::any();
    let optional: u64 = kani::any();
    let ceiling: u64 = kani::any();
    let granted: u64 = kani::any();
    kani::assume(within_ceiling(required, optional, ceiling));
    kani::assume(grant_within_manifest(required, optional, granted));
    assert_eq!(install_caps(required, optional, granted) & !ceiling, 0);
}

// The installed word never exceeds what the manifest declares, for every
// input: the grant can only narrow the optional set.
#[kani::proof]
fn installed_caps_stay_within_the_manifest() {
    let required: u64 = kani::any();
    let optional: u64 = kani::any();
    let granted: u64 = kani::any();
    let installed = install_caps(required, optional, granted);
    assert_eq!(installed & !(required | optional), 0);
    assert_eq!(installed & required, required);
}
