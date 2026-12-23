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

//! The certificate and revocation list readers on any bytes: a certificate
//! read is within the size cap, its validity period runs forward and what
//! its issuer signed lies inside the input; a list read has its next update
//! after its this update.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nsh_cvm::x509::{parse, parse_crl, MAX_CRL};

fn inside(part: &[u8], whole: &[u8]) -> bool {
    let (p, w) = (part.as_ptr() as usize, whole.as_ptr() as usize);
    p >= w && p + part.len() <= w + whole.len()
}

fuzz_target!(|data: &[u8]| {
    if let Some(c) = parse(data) {
        assert!(data.len() <= 8192, "MAX_CERT, x509/parse.rs");
        assert!(c.not_before <= c.not_after);
        assert!(inside(c.tbs, data) && inside(c.sig, data) && inside(c.serial, data));
        assert!(c.valid_at(c.not_before) && c.valid_at(c.not_after));
    }
    if let Some(l) = parse_crl(data) {
        assert!(data.len() <= MAX_CRL);
        assert!(l.this_update < l.next_update);
        assert!(l.current(l.this_update) && !l.current(l.next_update));
    }
});
