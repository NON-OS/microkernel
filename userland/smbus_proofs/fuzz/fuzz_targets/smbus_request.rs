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

//! Any bytes as the transfer a client asks the SMBus driver for, through the
//! driver's own reader mounted by smbus_proofs: a transfer it takes names a
//! 7-bit address and carries exactly the bytes its kind and length call for,
//! the client's own, none for a read and 1 to 32 for a block.

#![no_main]

use libfuzzer_sys::fuzz_target;
use smbus_proofs::xfer::{parse, Kind, BLOCK_MAX, HEAD};

fuzz_target!(|p: &[u8]| {
    let Some(x) = parse(p) else { return };
    assert!(x.addr <= 0x7F, "a 7-bit address");
    let carried = p.len() - HEAD;
    assert_eq!(usize::from(x.len), carried, "exactly the bytes its length names");
    let want = match (x.kind, x.read) {
        (_, true) => 0..=0,
        (Kind::Block, false) => 1..=BLOCK_MAX,
        (Kind::WordData, false) => 2..=2,
        (Kind::ByteData, false) => 1..=1,
        _ => 0..=0,
    };
    assert!(want.contains(&carried), "what its kind calls for");
    assert_eq!(&x.data[..carried], &p[HEAD..], "the client's own bytes");
    assert!(x.data[carried..].iter().all(|&b| b == 0));
});
