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
//! Reads with several in flight come back in the order they were started,
//! each holding the bytes of its own span, and every byte is counted once.

use crate::direct::Direct;
use crate::parts::Part;
use tide_engine::tide::Prefetch;

#[test]
fn reads_in_flight_are_taken_in_the_order_they_were_started() {
    let dir = std::env::temp_dir().join(format!("tide-depth-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bytes: Vec<u8> =
        (0..4_000_000u32).map(|i| (i.wrapping_mul(2654435761) >> 24) as u8).collect();
    let path = dir.join("m");
    std::fs::write(&path, &bytes).unwrap();
    let file = crate::direct::open(&path, false).unwrap();
    for depth in [1, 4, 8] {
        let part = Part { start: 0, len: bytes.len() as u64, file: file.try_clone().unwrap() };
        let mut io = Direct::new(vec![part], depth);
        // Large and small spans mixed, so later ones finish before earlier.
        let spans: Vec<(u64, u64)> = (0..64u64)
            .map(|k| {
                let start = (k * 61_441) % 3_000_000;
                (start, start + if k % 3 == 0 { 900_000 } else { 1_000 + k * 17 })
            })
            .collect();
        spans.iter().for_each(|&(s, e)| io.start(s, e));
        for &(s, e) in &spans {
            let b = io.take().unwrap();
            let at = (s - b.base) as usize;
            assert_eq!(&b.data()[at..at + (e - s) as usize], &bytes[s as usize..e as usize]);
            io.give(b);
        }
        let want: u64 = spans.iter().map(|(s, e)| e - s).sum();
        assert_eq!(io.bytes_read(), want, "depth {depth}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
