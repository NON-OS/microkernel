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

//! Any BAR, request and set of protected ranges through the window of a
//! `MkMmioMap` request (src/hardware/broker/mmio/window.rs, as it ships),
//! against a walk of the request's pages one by one: the window maps every
//! page from the request's first up to, and not including, the first page
//! any protected range touches; it is refused when that is the first page,
//! or when the request reaches past the BAR; and what it maps never holds a
//! byte of a protected range, never starts before the request's page and
//! never ends past the request's last page.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/hardware/broker/mmio/window.rs"]
mod window;

use window::{window, Window, WindowError, PAGE_SIZE};

fn word(b: &[u8], at: usize) -> u64 {
    let mut w = [0u8; 8];
    w.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(w)
}

/// A value near a page boundary, near the end of the address space, or any.
fn shaped(raw: u64, near: u64) -> u64 {
    match raw % 4 {
        0 => near.wrapping_add((raw >> 2) % (4 * PAGE_SIZE)),
        1 => u64::MAX - (raw >> 2) % (4 * PAGE_SIZE),
        2 => ((raw >> 2) % 64) * PAGE_SIZE / 2,
        _ => raw >> 2,
    }
}

/// The window walked a page at a time, with no rule of the shipped file.
fn model(
    base: u64,
    size: u64,
    offset: u64,
    length: u64,
    protected: &[(u64, u64)],
) -> Result<Window, WindowError> {
    if length == 0 {
        return Err(WindowError::ZeroLength);
    }
    let start = base.checked_add(offset).ok_or(WindowError::Overflow)?;
    let end = start.checked_add(length).ok_or(WindowError::Overflow)?;
    let bar_end = base.checked_add(size).ok_or(WindowError::Overflow)?;
    if end > bar_end {
        return Err(WindowError::BadRange);
    }
    let first = start - start % PAGE_SIZE;
    let last = (end - 1) - (end - 1) % PAGE_SIZE;
    if last.checked_add(PAGE_SIZE).is_none() {
        return Err(WindowError::Overflow);
    }
    let touched =
        |page: u64| protected.iter().any(|&(lo, hi)| lo < hi && lo < page + PAGE_SIZE && hi > page);
    let mut page = first;
    let mut kept_end = end;
    loop {
        if touched(page) {
            kept_end = kept_end.min(page);
            break;
        }
        if page == last {
            break;
        }
        page += PAGE_SIZE;
    }
    if kept_end <= start {
        return Err(WindowError::Protected);
    }
    let page_end = (kept_end - 1) - (kept_end - 1) % PAGE_SIZE + PAGE_SIZE;
    Ok(Window {
        page_start: first,
        page_bytes: page_end - first,
        in_page: start - first,
        usable: kept_end - start,
    })
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 32 {
        return;
    }
    let base = shaped(word(data, 0), 0xF7E3_6000);
    let size = shaped(word(data, 8), 0);
    let offset = shaped(word(data, 16), 0);
    // At most 64 pages, so the walk stays short.
    let length = shaped(word(data, 24), 0) % (64 * PAGE_SIZE + 1);
    let protected: Vec<(u64, u64)> = data[32..]
        .chunks_exact(16)
        .take(4)
        .map(|c| {
            let lo = base
                .wrapping_add(shaped(word(c, 0), 0) % (80 * PAGE_SIZE))
                .wrapping_sub(8 * PAGE_SIZE);
            (lo, lo.wrapping_add(shaped(word(c, 8), 0) % (4 * PAGE_SIZE)))
        })
        .collect();
    let got = window(base, size, offset, length, &protected);
    assert_eq!(
        got,
        model(base, size, offset, length, &protected),
        "{base:#x} {size:#x} {offset:#x} {length:#x} {protected:x?}"
    );
    if let Ok(w) = got {
        assert_eq!(w.page_start % PAGE_SIZE, 0);
        assert_eq!(w.page_bytes % PAGE_SIZE, 0);
        for &(lo, hi) in &protected {
            assert!(
                lo >= hi || hi <= w.page_start || lo >= w.page_start + w.page_bytes,
                "a protected byte is mapped"
            );
        }
    }
});
