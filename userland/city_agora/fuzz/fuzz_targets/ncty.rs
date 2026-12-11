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
//! Any bytes as an NCTY frame: refused with words of its own, or read as
//! the frame whose bytes are the input, byte for byte. So no two inputs
//! read as one frame, and the City never acts on bytes it did not read.

#![no_main]

use city_agora::{decode, MAX_FRAME};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    match decode(data) {
        Ok(frame) => {
            let bytes = frame.encode().expect("a frame read is a frame that fits");
            assert_eq!(bytes, data);
            assert!(bytes.len() <= MAX_FRAME);
        }
        Err(e) => assert!(!e.says().is_empty()),
    }
});
