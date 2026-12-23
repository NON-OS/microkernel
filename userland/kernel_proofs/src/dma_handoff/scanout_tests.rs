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

//! Count and overflow, the scanout, Hardened, and a seeded record walk.

use super::dma::*;
use super::dma_rule::{check, DmaRefusal, DmaVerdict};
use super::tests::{good, master, refused, FB, SCAN};

#[test]
fn count_and_overflow_are_checked() {
    let mut r = good();
    r.count = MAX_DMA_MASTERS as u8 + 1;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Count));
    let mut r = good();
    r.flags = DMA_FLAG_OVERFLOW;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Count), "overflow, table not full");
    let mut r = good();
    r.flags = DMA_FLAG_OVERFLOW;
    r.count = MAX_DMA_MASTERS as u8;
    for (i, m) in r.masters.iter_mut().enumerate().skip(1) {
        *m = master(i as u8, DMA_REASON_UNSTOPPED);
    }
    let DmaVerdict::Accepted(a) = check(true, &r, Some(FB), false, |_| false) else { panic!() };
    assert!(!a.entries_trusted, "under overflow no entry is trusted");
    assert_eq!(a.unstopped, MAX_DMA_MASTERS as u8 - 1);
}

#[test]
fn the_scanout_is_exactly_the_framebuffer_rounded_out() {
    let cases = [
        (SCAN.0 + 0x1000, SCAN.1 - 0x1000),
        (SCAN.0, SCAN.1 - 0x1000),
        (SCAN.0, SCAN.1 + 0x1000),
        (SCAN.0 + 0x10, SCAN.1),
        (0, SCAN.1),
    ];
    for (base, len) in cases {
        let mut r = good();
        (r.scanout_base, r.scanout_len) = (base, len);
        assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Scanout), "{base:#x}+{len:#x}");
    }
    let mut r = good();
    r.scanout_len = 0;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Scanout), "a base with no length");
    assert_eq!(refused(&good(), None, false), Some(DmaRefusal::Scanout), "no framebuffer");
    let mut r = good();
    r.masters[0].reason = DMA_REASON_UNSTOPPED;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Scanout), "no owner listed");
    let mut r = good();
    (r.scanout_base, r.scanout_len) = (!0xFFF, 0x1000);
    assert_eq!(refused(&r, Some((u64::MAX - 0x10, 0x20)), false), Some(DmaRefusal::Scanout));
}

#[test]
fn an_endpoint_that_would_not_stop_is_a_refusal_only_when_hardened() {
    let mut r = good();
    r.count = 2;
    r.masters[1] = master(3, DMA_REASON_UNSTOPPED);
    assert_eq!(refused(&r, Some(FB), true), Some(DmaRefusal::Unstopped));
    let DmaVerdict::Accepted(a) = check(true, &r, Some(FB), false, |_| false) else { panic!() };
    assert_eq!(a.unstopped, 1);
}

/// A seeded walk over arbitrary records: the rule never panics, and what
/// it accepts holds every invariant the kernel then relies on.
#[test]
fn arbitrary_records_never_panic_and_accepted_ones_hold() {
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut accepted = 0;
    for _ in 0..200_000 {
        let mut r = if next() % 4 == 0 { DmaHandoff::default() } else { good() };
        for _ in 0..(next() % 4) {
            let v = next();
            match v % 9 {
                0 => r.magic = v as u32,
                1 => r.preboot = (v >> 8) as u8 % 4,
                2 => r.count = (v >> 8) as u8 % 20,
                3 => r.flags = (v >> 8) as u8 & 3,
                4 => r.scanout_base = (v >> 8) & !0xFFF,
                5 => r.scanout_len = (v >> 8) % 0x50_0000,
                6 => {
                    r.masters[(v >> 8) as usize % 16] = master((v >> 16) as u8, (v >> 24) as u8 % 3)
                }
                7 => r.masters[(v >> 8) as usize % 16].devfn = (v >> 16) as u8,
                _ => r.reserved = (v >> 8) as u8 % 2,
            }
        }
        let fb = if next() % 8 == 0 { None } else { Some(FB) };
        let hardened = next() % 2 == 0;
        if let DmaVerdict::Accepted(a) = check(true, &r, fb, hardened, |_| false) {
            accepted += 1;
            assert_eq!(r.magic, DMA_HANDOFF_MAGIC);
            assert!(usize::from(r.count) <= MAX_DMA_MASTERS && r.preboot <= 2);
            assert!(!hardened || a.unstopped == 0);
            assert_eq!(a.entries_trusted, r.flags & DMA_FLAG_OVERFLOW == 0);
            let used = &r.masters[..usize::from(r.count)];
            assert!(used.iter().all(|m| m.reason == 1 || m.reason == 2));
            if let Some(range) = a.scanout {
                assert_eq!(range, SCAN);
                assert!(used.iter().any(|m| m.reason == DMA_REASON_SCANOUT));
            }
        }
    }
    assert!(accepted > 1_000, "the walk reaches accepted records ({accepted})");
}
