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

//! The tree testimages/tree.py writes into every image, made again here so
//! a test knows each byte a file must hold.

pub fn stream(seed: u64, n: usize) -> Vec<u8> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

/// Every file of the tree, by path, with its bytes.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let mut f: Vec<(String, Vec<u8>)> = vec![
        ("/hello.txt".into(), b"hello from a FAT volume\n".to_vec()),
        ("/empty.txt".into(), Vec::new()),
        ("/lower.txt".into(), b"a short name in lower case\n".to_vec()),
        ("/Long File Name With Spaces.txt".into(), b"long names come in pieces\n".to_vec()),
        ("/Ünïcödé €.txt".into(), "names past ASCII: Ünïcödé €\n".as_bytes().to_vec()),
        ("/Dir/Sub/deep.bin".into(), stream(1, 30_000)),
        ("/gap_b.bin".into(), stream(3, 3_000)),
        ("/frag.bin".into(), stream(4, 20_000)),
    ];
    for i in 0..40 {
        f.push((format!("/many/file{i:02}.txt"), format!("file {i} of many\n").into_bytes()));
    }
    f
}
