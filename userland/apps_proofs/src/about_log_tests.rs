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

//! The firmware event log's length on About's Verify screen.

use crate::about::log_words::log_words;

fn said(len: u32) -> String {
    let mut out = [0u8; 40];
    let n = log_words(len, &mut out);
    String::from_utf8(out[..n].to_vec()).unwrap()
}

#[test]
fn about_log_words_name_the_length_or_its_absence() {
    assert_eq!(said(0), "no event log", "the loader carried none");
    assert_eq!(said(1), "event log 1 byte");
    assert_eq!(said(4096), "event log 4096 bytes");
    assert_eq!(said(u32::MAX), "event log 4294967295 bytes", "the longest, 26 bytes");
}
