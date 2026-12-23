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

//! The NEON path: four pixels at a time. Every AArch64 CPU this system runs
//! programs on has it, and the kernel saves its registers for each thread.

use core::arch::aarch64::*;

use crate::blend::{OVER_COLOUR, SRC_OVER, SRC_UNDER};

/// The alpha byte of each pixel, four times over: which byte of a block each
/// byte of the answer is.
const ALPHA_OF: [u8; 16] = [3, 3, 3, 3, 7, 7, 7, 7, 11, 11, 11, 11, 15, 15, 15, 15];
const ALPHA: u32 = 0xFF00_0000;

/// Alpha set on whole blocks of four pixels; returns the bytes done.
///
/// # Safety
/// The processor runs NEON.
#[target_feature(enable = "neon")]
pub unsafe fn opaque(row: &mut [u8]) -> usize {
    let n = row.len() / 16 * 16;
    let alpha = vreinterpretq_u8_u32(vdupq_n_u32(ALPHA));
    let mut i = 0;
    while i < n {
        let p = row.as_mut_ptr().add(i);
        vst1q_u8(p, vorrq_u8(vld1q_u8(p), alpha));
        i += 16;
    }
    n
}

/// `scalar::over` on the first `n` bytes, `n` a whole number of blocks.
/// `src` is read only by the modes that use it, and may be `dst`.
///
/// # Safety
/// The processor runs NEON; `dst`, and `src` for the modes that read it,
/// hold `n` bytes.
#[target_feature(enable = "neon")]
pub unsafe fn blend<const M: u8>(dst: *mut u8, src: *const u8, n: usize, colour: u32) {
    let c = vreinterpretq_u8_u32(vdupq_n_u32(colour));
    let alpha_of = vld1q_u8(ALPHA_OF.as_ptr());
    let mut i = 0;
    while i < n {
        let dp = dst.add(i);
        let d = vld1q_u8(dp);
        let (u, l) = match M {
            SRC_OVER => (vld1q_u8(src.add(i)), d),
            SRC_UNDER => (d, vld1q_u8(src.add(i))),
            OVER_COLOUR => (vld1q_u8(src.add(i)), c),
            _ => (d, c),
        };
        // All four upper pixels opaque: over gives the upper ones exactly,
        // so they are stored as they are, or left where they already lie.
        let a = vqtbl1q_u8(u, alpha_of);
        if vminvq_u8(a) == 0xFF {
            if M == SRC_OVER || M == OVER_COLOUR {
                vst1q_u8(dp, u);
            }
        } else {
            vst1q_u8(dp, over4(u, l, vmvnq_u8(a)));
        }
        i += 16;
    }
}

/// Four pixels: `u + div255(l * keep + 127)` a channel, held at 255.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn over4(u: uint8x16_t, l: uint8x16_t, keep: uint8x16_t) -> uint8x16_t {
    let half = vdupq_n_u16(127);
    let lo = vmlal_u8(half, vget_low_u8(l), vget_low_u8(keep));
    let hi = vmlal_high_u8(half, l, keep);
    vqaddq_u8(u, div255(lo, hi))
}

/// `(v + (v >> 8) + 1) >> 8` on sixteen lanes, as bytes: `scalar::div255`,
/// which no `v` up to 65152 carries out of its 16 bits.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn div255(lo: uint16x8_t, hi: uint16x8_t) -> uint8x16_t {
    let one = vdupq_n_u16(1);
    let lo = vaddq_u16(vsraq_n_u16::<8>(lo, lo), one);
    let hi = vaddq_u16(vsraq_n_u16::<8>(hi, hi), one);
    vshrn_high_n_u16::<8>(vshrn_n_u16::<8>(lo), hi)
}

/// The compositor's layer rule (`composite::scalar`) on the first `n`
/// bytes, `n` a whole number of blocks. A block all opaque is stored as it
/// is and one all clear is skipped, as the plain path's runs are.
///
/// # Safety
/// The processor runs NEON; both hold `n` bytes and do not overlap.
#[target_feature(enable = "neon")]
pub unsafe fn composite(dst: *mut u8, src: *const u8, n: usize) {
    let alpha_of = vld1q_u8(ALPHA_OF.as_ptr());
    let alpha = vreinterpretq_u8_u32(vdupq_n_u32(ALPHA));
    let mut i = 0;
    while i < n {
        let s = vld1q_u8(src.add(i));
        let a = vqtbl1q_u8(s, alpha_of);
        if vminvq_u8(a) == 0xFF {
            vst1q_u8(dst.add(i), s);
        } else if vmaxvq_u8(a) != 0 {
            let d = vld1q_u8(dst.add(i));
            let ia = vmvnq_u8(a);
            let lo = vmull_u8(vget_low_u8(s), vget_low_u8(a));
            let lo = vmlal_u8(lo, vget_low_u8(d), vget_low_u8(ia));
            let hi = vmlal_high_u8(vmull_high_u8(s, a), d, ia);
            let mixed = vorrq_u8(div255(lo, hi), alpha);
            // A clear pixel keeps what was there, alpha and all.
            vst1q_u8(dst.add(i), vbslq_u8(vceqzq_u8(a), d, mixed));
        }
        i += 16;
    }
}
