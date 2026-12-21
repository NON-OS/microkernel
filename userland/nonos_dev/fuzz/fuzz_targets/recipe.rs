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

//! The recipe file a build leaves under out/: any bytes read as a digest
//! or as nothing, never a panic, and a digest that reads writes back as
//! exactly the bytes it was read from, one line end aside. So no two files
//! read as one digest, and no file reads as a digest build would not write.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_dev::{recipe_of, recipe_text};

fuzz_target!(|data: &[u8]| {
    if let Some(d) = recipe_of(data) {
        let body = data.strip_suffix(b"\n").unwrap_or(data);
        assert_eq!(recipe_text(&d).as_bytes(), body);
    }
});
