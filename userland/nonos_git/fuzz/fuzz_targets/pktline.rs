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
//! Every pkt-line a server can send: lengths, flushes, truncation.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::read_pkt;

fuzz_target!(|data: &[u8]| {
    let mut at = 0usize;
    while at < data.len() {
        match read_pkt(&data[at..]) {
            Ok((_, used)) => {
                assert!(used >= 4 && used <= data.len() - at, "a packet claims bytes it does not have");
                at += used;
            }
            Err(_) => break,
        }
    }
});
