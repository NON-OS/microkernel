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

use super::{compiler_fence, volatile_write};

#[inline(never)]
pub fn ct_conditional_move(dst: &mut [u8], src: &[u8], cond: bool) {
    if dst.len() != src.len() {
        return;
    }
    let mask = (-(cond as i8)) as u8;
    for i in 0..dst.len() {
        dst[i] = (mask & src[i]) | (!mask & dst[i]);
    }
    compiler_fence();
}

#[inline(never)]
pub fn ct_conditional_swap(a: &mut [u8], b: &mut [u8], cond: bool) {
    if a.len() != b.len() {
        return;
    }
    let mask = (-(cond as i8)) as u8;
    for i in 0..a.len() {
        let t = mask & (a[i] ^ b[i]);
        a[i] ^= t;
        b[i] ^= t;
    }
    compiler_fence();
}

#[inline(never)]
pub fn ct_conditional_swap_32(a: &mut [u8; 32], b: &mut [u8; 32], cond: bool) {
    let mask = (-(cond as i8)) as u8;
    for i in 0..32 {
        let t = mask & (a[i] ^ b[i]);
        a[i] ^= t;
        b[i] ^= t;
    }
    compiler_fence();
}

#[inline(never)]
pub fn secure_zero(data: &mut [u8]) {
    volatile_fill(data, 0x00);
    compiler_fence();
}

#[inline(never)]
pub fn secure_erase(data: &mut [u8]) {
    volatile_fill(data, 0x00);
    compiler_fence();
    volatile_fill(data, 0xFF);
    compiler_fence();
    volatile_fill(data, 0x00);
    compiler_fence();
}

/// Every element of `data` set to `val`, one volatile store each, so the
/// stores are not removed as dead; through the one primitive the extraction
/// models (`volatile_write`), in an indexed loop it translates.
pub fn volatile_fill<T: Copy>(data: &mut [T], val: T) {
    let mut i = 0;
    while i < data.len() {
        volatile_write(&mut data[i], val);
        i += 1;
    }
}

#[inline(never)]
pub fn ct_copy(dst: &mut [u8], src: &[u8]) {
    let len = dst.len().min(src.len());
    dst[..len].copy_from_slice(&src[..len]);
    for byte in &mut dst[len..] {
        let val = *byte;
        volatile_write(byte, val);
    }
    compiler_fence();
}
