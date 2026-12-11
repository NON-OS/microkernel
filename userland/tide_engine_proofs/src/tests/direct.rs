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
//! The direct reader of the host returns the bytes of the file for any span, aligned
//! or not, and refuses a span past the end of the file.

use crate::rng::Rng;
use tide_bench::direct::{open, Direct, ALIGN};
use tide_bench::parts::Part;
use tide_engine::tide::{IoError, Prefetch};

#[test]
fn spans_read_back_exactly() {
    let data = Rng(9).bytes(3 * ALIGN as usize + 1234);
    let path = std::env::temp_dir().join(format!("tide-direct-{}", std::process::id()));
    std::fs::write(&path, &data).unwrap();
    // tmpfs refuses O_DIRECT; the buffered path reads through the same code.
    let file = open(&path, true).or_else(|_| open(&path, false)).unwrap();
    let mut io = Direct::new(vec![Part { start: 0, len: data.len() as u64, file }], 1);
    let spans = [(0u64, 10u64), (5, 4100), (4096, 8192), (100, data.len() as u64)];
    for (s, e) in spans {
        io.start(s, e);
    }
    for (s, e) in spans {
        let buf = io.take().unwrap();
        assert_eq!(buf.base % ALIGN, 0);
        assert_eq!(buf.data().as_ptr() as u64 % ALIGN, 0, "direct I/O needs aligned memory");
        let at = (s - buf.base) as usize;
        assert_eq!(&buf.data()[at..at + (e - s) as usize], &data[s as usize..e as usize]);
        io.give(buf);
    }
    let mut small = [0u8; 77];
    io.read_at(4090, &mut small).unwrap();
    assert_eq!(&small[..], &data[4090..4167]);
    io.start(0, data.len() as u64 + 1);
    assert_eq!(io.take().err(), Some(IoError::Range));
    std::fs::remove_file(path).unwrap();
}
