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
//! One body against its TOML section: the size, and the bytes of every field at
//! its offset, with no gap, overlap or field the other side lacks.

use crate::spec;
use tide_abi::{Body, Writer};

pub enum V {
    N(u64),
    D([u8; 32]),
    Bytes(Vec<u8>),
}

fn bytes_of(v: &V, width: usize) -> Vec<u8> {
    match v {
        V::N(n) => n.to_le_bytes()[..width].to_vec(),
        V::D(d) => d.to_vec(),
        V::Bytes(b) => b.clone(),
    }
}

pub fn encoded<B: Body>(body: &B) -> Vec<u8> {
    let mut buf = vec![0u8; B::SIZE];
    let mut w = Writer::new(&mut buf);
    body.put(&mut w).expect("a body fits its own size");
    assert_eq!(w.len(), B::SIZE, "a body writes exactly its size");
    buf
}

pub fn check_bytes(section: &str, bytes: &[u8], expect: &[(&str, V)]) {
    assert_eq!(spec::number(section, "size_bytes") as usize, bytes.len(), "[{section}] size");
    let fields = spec::fields(section);
    assert_eq!(fields.len(), expect.len(), "[{section}] field count");
    let mut end = 0;
    for (name, f) in &fields {
        let w = spec::width(&f.ty);
        assert_eq!(f.offset, end, "[{section}] {name} leaves a gap or overlaps");
        end = f.offset + w;
        let (_, v) = expect
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("[{section}] {name} has no expected value"));
        let want = bytes_of(v, w);
        assert_eq!(&bytes[f.offset..end], &want[..], "[{section}] {name} bytes");
        if let (Some(pinned), V::N(n)) = (f.value, v) {
            assert_eq!(pinned, *n, "[{section}] {name} pinned value");
        }
    }
    assert_eq!(end, bytes.len(), "[{section}] fields end short of the size");
}

pub fn check<B: Body>(section: &str, body: &B, expect: &[(&str, V)]) {
    check_bytes(section, &encoded(body), expect);
}
