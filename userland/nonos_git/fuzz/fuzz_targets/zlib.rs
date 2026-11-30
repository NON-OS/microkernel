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
//! Inflate over any bytes, and deflate then inflate giving back the input.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::{compress, decompress};

fuzz_target!(|data: &[u8]| {
    let _ = decompress(data);
    assert_eq!(decompress(&compress(data)).as_deref(), Ok(data));
});
