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

//! Differential proofs: the real buddy arithmetic, included via `#[path]`, run
//! against the executable spec over sampled inputs.

use crate::bounds::piece;
use crate::bounds::writable::{covers, range};
use crate::buddy::constants::helpers::{buddy_address, order_to_size, size_to_order};
use crate::buddy::constants::orders::{MAX_ORDER, MIN_ORDER};
use crate::buddy::constants::sizes::MAX_BLOCK_SIZE;
use crate::context::rflags::{sanitize, sanitize_user};
use crate::phys::bitmap::index::{bit_mask, byte_of};
use crate::ring::ring_math::{is_full, wrap};
use crate::spawn::caps_bits::{grant_within_manifest, install_caps, within_ceiling};
use crate::spec;

// Buddy allocator: verification/lean Nonos/Buddy.lean.

#[test]
fn order_to_size_is_the_power_of_two() {
    for k in 0..40usize {
        assert_eq!(order_to_size(k), 1usize << k);
        assert_eq!(order_to_size(k), spec::buddy_order_size(k));
        assert!(order_to_size(k).is_power_of_two());
    }
}

#[test]
fn splitting_conserves_size() {
    for k in 1..40usize {
        assert_eq!(order_to_size(k), 2 * order_to_size(k - 1));
    }
}

#[test]
fn a_buddy_of_a_buddy_is_the_block_itself() {
    for a in (0..200_000u64).step_by(7) {
        for o in 0..30usize {
            assert_eq!(buddy_address(buddy_address(a, o), o), a);
        }
    }
}

#[test]
fn size_to_order_covers_the_request_and_stays_in_range() {
    for size in 1..MAX_BLOCK_SIZE {
        let order = size_to_order(size);
        assert!((MIN_ORDER..=MAX_ORDER).contains(&order));
        // the chosen block is large enough to hold the request
        assert!(order_to_size(order) >= size || order == MAX_ORDER);
    }
}

// Bitmap allocator: verification/lean Nonos/Bitmap.lean.

#[test]
fn byte_and_mask_agree_with_spec() {
    for idx in 0..200_000usize {
        assert_eq!(byte_of(idx), spec::bitmap_byte_of(idx));
        assert_eq!(bit_mask(idx), spec::bitmap_bit_mask(idx));
    }
}

#[test]
fn each_index_selects_exactly_one_bit_and_reconstructs() {
    for idx in 0..200_000usize {
        assert!(bit_mask(idx).is_power_of_two(), "a mask selects exactly one bit");
        assert_eq!(
            byte_of(idx) * 8 + (idx % 8),
            idx,
            "byte times eight plus bit position is the index"
        );
    }
}

#[test]
fn the_eight_bits_of_a_byte_are_distinct_and_cover_it() {
    for base in (0..80_000usize).step_by(8) {
        let mut seen = 0u8;
        for b in 0..8 {
            let m = bit_mask(base + b);
            assert_eq!(seen & m, 0, "no two bits in a byte share a mask");
            seen |= m;
        }
        assert_eq!(seen, 0xff, "the eight masks cover the whole byte");
    }
}

// Input ring index arithmetic: verification/lean Nonos/Ring.lean.

#[test]
fn wrap_agrees_with_spec_and_stays_in_bounds() {
    for cap in 1..64usize {
        for pos in 0..cap {
            let w = wrap(pos, cap);
            assert_eq!(w, spec::ring_wrap(pos, cap));
            assert!(w < cap, "a wrapped index stays within the capacity");
        }
    }
}

#[test]
fn a_full_ring_is_detected_when_the_head_would_reach_the_tail() {
    for cap in 2..64usize {
        for head in 0..cap {
            for tail in 0..cap {
                assert_eq!(is_full(head, tail, cap), wrap(head, cap) == tail);
            }
        }
    }
}

// Relocation-target bounds: verification/lean Nonos/Bounds.lean.

fn covered(addr: u64, size: u64, start: u64, seg: u64) -> bool {
    range(start, seg).is_some_and(|r| covers(&[r], addr, size))
}

#[test]
fn covers_agrees_with_spec_and_confines_the_access() {
    for start in 0..20u64 {
        for seg in 0..20u64 {
            for addr in 0..25u64 {
                for size in 0..8u64 {
                    assert_eq!(covered(addr, size, start, seg), spec::in_range(addr, size, start, seg));
                }
            }
        }
    }
    assert!(covered(10, 4, 8, 8), "an access inside the segment is in range");
    assert!(!covered(14, 4, 8, 8), "an access past the segment end is out of range");
    assert!(!covered(u64::MAX, 2, 0, 100), "a wrapping access is out of range");
    assert!(!covered(0, 1, u64::MAX, 2), "a segment whose end wraps admits nothing");
}

#[test]
fn covers_admits_a_write_inside_any_one_of_several_segments() {
    let segs = [range(0x1000, 0x1000).unwrap(), range(0x4000, 0x100).unwrap()];
    assert!(covers(&segs, 0x1ff8, 8));
    assert!(covers(&segs, 0x40f8, 8));
    assert!(!covers(&segs, 0x1ffc, 8), "a write across a segment end is refused");
    assert!(!covers(&segs, 0x3000, 8), "a write between segments is refused");
    assert!(!covers(&[], 0x1000, 8), "no segment admits nothing");
}

#[test]
fn the_pieces_of_a_span_tile_it_one_page_at_a_time() {
    for va in [0u64, 1, 7, 8, 4088, 4092, 4095, 4096, 8191] {
        for total in 0..9000usize {
            let mut done = 0;
            while let Some((page, offset, at, len)) = piece(va, done, total) {
                assert_eq!(at, done);
                assert_eq!(page + offset as u64, va + done as u64, "a piece starts where the last ended");
                assert!(len > 0 && offset + len <= 4096, "a piece stays inside its page");
                done += len;
            }
            assert_eq!(done, total, "the pieces cover the span exactly");
        }
    }
    for va in (0..3 * 4096u64).step_by(8) {
        assert_eq!(piece(va, 0, 8).map(|p| p.3), Some(8), "an aligned word is one piece");
    }
}

// Restored RFLAGS: verification/lean Nonos/Rflags.lean.

#[test]
fn sanitized_rflags_agrees_with_the_spec() {
    // Every single-bit pattern, every pair of the flag bits that matter, and
    // the all-ones case: enough to pin the mask bit for bit.
    for bit in 0..64 {
        let saved = 1u64 << bit;
        assert_eq!(sanitize(saved), spec::sanitize_rflags(saved), "bit {bit}");
    }
    for a in 0..24 {
        for b in 0..24 {
            let saved = (1u64 << a) | (1u64 << b);
            assert_eq!(sanitize(saved), spec::sanitize_rflags(saved), "bits {a},{b}");
        }
    }
    assert_eq!(sanitize(u64::MAX), spec::sanitize_rflags(u64::MAX));
    assert_eq!(sanitize(0), spec::sanitize_rflags(0));
}

#[test]
fn a_restored_context_never_carries_a_privileged_flag() {
    // TF, DF, IOPL low and high, NT, RF, VM, AC, VIF, VIP.
    let privileged = [8, 10, 12, 13, 14, 16, 17, 18, 19, 20];
    for bit in privileged {
        let out = sanitize(u64::MAX);
        assert_eq!(out & (1 << bit), 0, "bit {bit} survived");
        assert_eq!(sanitize_user(u64::MAX) & (1 << bit), 0, "bit {bit} survived a user resume");
    }
    assert_eq!(sanitize(0) & 2, 2, "the reserved bit is restored");
}

#[test]
fn sanitizing_rflags_never_grants_a_bit() {
    for bit in 0..64 {
        let saved = 1u64 << bit;
        let out = sanitize(saved);
        assert_eq!(out & !(saved | 2), 0, "bit {bit} appeared from nowhere");
        assert_eq!(sanitize(out), out, "bit {bit} is not idempotent");
    }
}

#[test]
fn only_the_user_resume_enables_interrupts() {
    // A CPL=0 continuation saved with IF=0 has to resume with IF=0, or the
    // timer lands on a path already holding a scheduler lock.
    assert_eq!(sanitize(0) & (1 << 9), 0);
    assert_eq!(sanitize(1 << 9) & (1 << 9), 1 << 9);
    assert_eq!(sanitize_user(0) & (1 << 9), 1 << 9);
}

// Spawn capability ceiling: verification/lean Nonos/SpawnCaps.lean.

#[test]
fn the_spawn_gate_agrees_with_the_spec() {
    let vals: [u64; 9] = [0, 1, 2, 3, 0xF0, 0xFF, 0x8000_0000_0000_0000, u64::MAX, 0x0F0F_0F0F];
    for &r in &vals {
        for &o in &vals {
            for &c in &vals {
                assert_eq!(within_ceiling(r, o, c), spec::spawn_within_ceiling(r, o, c));
                assert_eq!(
                    grant_within_manifest(r, o, c),
                    spec::spawn_grant_within_manifest(r, o, c)
                );
                assert_eq!(install_caps(r, o, c), spec::spawn_install_caps(r, o, c));
            }
        }
    }
}

#[test]
fn a_capsule_never_installs_above_its_publisher_ceiling() {
    // The composition that matters: the ceiling comes from the signed NØNOS ID
    // certificate, and install_caps is what reaches the PCB.
    let vals: [u64; 8] = [0, 1, 3, 0xF0, 0xFF, 0xDEAD_BEEF, u64::MAX, 0x0F0F_0F0F];
    for &r in &vals {
        for &o in &vals {
            for &c in &vals {
                if !within_ceiling(r, o, c) {
                    continue;
                }
                for &g in &vals {
                    if !grant_within_manifest(r, o, g) {
                        continue;
                    }
                    let installed = install_caps(r, o, g);
                    assert_eq!(installed & !c, 0, "installed authority escaped the ceiling");
                }
            }
        }
    }
}

#[test]
fn required_capabilities_survive_an_empty_grant() {
    // Required caps are deliberately not attenuated by the grant, so the
    // ceiling is the only bound. Pin that rather than let it drift.
    for &r in &[0u64, 1, 0xFF, u64::MAX] {
        for &o in &[0u64, 1, 0xFF, u64::MAX] {
            assert_eq!(install_caps(r, o, 0), r);
            assert_eq!(install_caps(r, o, u64::MAX), r | o);
            assert_eq!(install_caps(r, o, 0) & !r, 0);
        }
    }
}

