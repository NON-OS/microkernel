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

#![no_std]
#![no_main]

extern crate alloc;

mod city;

use nonos_app_skeleton::run;

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
/* The neon look buffers and caches (its G-buffers, the kept sea, the
 * tower sprites) are about 50 MB at the picture both 1080p and 4K draw;
 * the trail of the grade is the size of the window again. At 4K neon the worst case
 * measured 84 of 96 MiB with the trail shed, so the cap leaves the trail
 * room. The heap maps 8 MiB and grows only as blocks need it, so a small
 * screen pays for none of the cap. The caches are taken only while the heap
 * has room beyond a reserve for each frame (city/budget.rs), and a look
 * buffers are let go when another look shows. If the claim fails the
 * skeleton keeps the default, and the caches stay small. */
const CITY_HEAP: usize = 128 * 1024 * 1024;

/// # Safety
///
/// This is the capsule entry point. The loader calls it exactly once on a
/// freshly initialized stack with no live Rust state, and it never returns.
/// It must not be called from Rust code.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    let _ = nonos_libc::heap_init_sized(CITY_HEAP);
    run(city::CityApp::new)
}
