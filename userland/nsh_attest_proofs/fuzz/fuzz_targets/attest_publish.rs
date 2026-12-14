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

//! The publish document (ADR 0003): one that parses lies inside its cap,
//! starts with its magic and version and ends with its point; one that
//! passes the check carries as its signer the qualified name of the key it
//! carries, so nothing passes that the carried key did not sign as a
//! publish key.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nsh_attest::publish::{check_publish, qualified_name, Publish, MAX_PUB};

fuzz_target!(|data: &[u8]| {
    if let Ok(p) = Publish::parse(data) {
        assert!(data.len() <= MAX_PUB);
        assert_eq!(&data[..12], b"NONOSPUB\0\0\0\x01");
        assert_eq!(&data[data.len() - 64..], p.ak_public);
        if let Ok(a) = check_publish(&p) {
            assert_eq!(a.signer, qualified_name(p.ak_public));
        }
    }
});
