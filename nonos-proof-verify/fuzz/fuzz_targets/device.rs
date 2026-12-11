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

//! Check the wire parser and canonical round trip for raw device entries.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_proof_abi::{decode_device, encode_device};

fuzz_target!(|bytes: &[u8]| {
    if let Some((statement, proof)) = decode_device(bytes) {
        assert_eq!(encode_device(&statement, &proof).as_deref(), Some(bytes));
    }
});
