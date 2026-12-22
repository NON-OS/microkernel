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
//! Any bytes as the state the browser keeps across runs, read as it reads
//! that file at start: it never panics, and what it reads, written back and
//! read again, writes the same bytes, so a saved state is always one the
//! browser reads as it saved it.

#![no_main]

use capsule_browser_proofs::browser::shell::store::codec::encode;
use capsule_browser_proofs::browser::shell::store::decode::decode;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let once = encode(&decode(data));
    assert_eq!(encode(&decode(&once)), once, "a written state reads back as written");
});
