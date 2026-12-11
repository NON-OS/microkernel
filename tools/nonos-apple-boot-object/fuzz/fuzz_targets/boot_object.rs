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

//! A boot object read as the stage reads it, from any bytes and any header
//! position: the carry header, the length, the image format of the kernel and
//! its signatures. Under fixed throwaway keys nothing can be admitted, so
//! every input must be refused without a panic.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_apple_boot_object::{check, Trust, PUBLIC_LEN};

fuzz_target!(|data: &[u8]| {
    let Some((&at, object)) = data.split_first() else { return };
    let trust = Trust {
        ed25519: [0x42; 32],
        mldsa65: Box::new([0x24; PUBLIC_LEN]),
        attest_root: [0x33; 32],
        floor: 0,
    };
    assert!(check(object, u64::from(at) * 16, &trust).is_err());
});
