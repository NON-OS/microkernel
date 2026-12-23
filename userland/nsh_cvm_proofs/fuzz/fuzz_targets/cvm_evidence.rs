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

//! The evidence readers on any bytes: an SNP report read is exactly the
//! report length and is the input; a TDX quote read ends where its
//! certification data ends, and its certification data, once read, holds a
//! PEM chain with no trailing zero byte.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nsh_cvm::snp::report;
use nsh_cvm::tdx::{quote, sigdata};

fuzz_target!(|data: &[u8]| {
    if let Some(r) = report::parse(data) {
        assert_eq!(r.bytes.len(), data.len());
        assert_eq!(r.bytes.as_ptr(), data.as_ptr());
    }
    if let Ok(q) = quote::parse(data) {
        assert!(q.signed.len() + q.sig_data.len() <= data.len());
        let end = |s: &[u8]| s.as_ptr() as usize + s.len();
        assert_eq!(end(q.sig_data), end(data));
        assert_eq!(q.signed.as_ptr(), data.as_ptr());
        if let Some(sd) = sigdata::parse(q.sig_data) {
            assert!(!sd.pem.ends_with(&[0]));
        }
    }
    if let Some(sd) = sigdata::parse(data) {
        assert!(!sd.pem.ends_with(&[0]));
    }
});
