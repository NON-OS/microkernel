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
//! Any bytes as an NRV1 review: refused, or read as the review whose
//! unsigned bytes and signature are the input, byte for byte. So the reader
//! accepts nothing the writer would not have written.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_review::{read, tag, SIG_LEN};

fuzz_target!(|data: &[u8]| {
    let Ok(r) = read(data) else { return };
    let body = r.unsigned().expect("a review read is a review the writer writes");
    assert_eq!(body.len() + SIG_LEN, data.len());
    assert_eq!(&data[..body.len()], &body[..]);
    let _ = tag(&r.listing, &r.receipt);
});
