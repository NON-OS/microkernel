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

//! The release vectors as nonos-sign/tests/vectors/extract.py writes them:
//! one field a line, hex for the bytes.

const VECTORS: &str = include_str!("../../../../nonos-sign/tests/vectors/release-0.9.4.json");

#[derive(Default, Clone)]
pub struct Vector {
    pub name: String,
    pub scheme: String,
    pub key: Vec<u8>,
    pub message: Vec<u8>,
    pub signature: Vec<u8>,
    pub expect: bool,
}

impl Vector {
    /// The capsule the vector was taken from, and whether its message is a
    /// certificate (else a manifest).
    pub fn capsule(&self) -> (&str, bool) {
        let (capsule, kind) = self.name.split_once(' ').expect("name is capsule and kind");
        (capsule, kind == "certificate")
    }
}

/// The release vectors, each signed in the committed chain.
pub fn all() -> Vec<Vector> {
    group(false)
}

/// The ed25519_edge group: the edge cases of the Ed25519 rule of
/// NKA-2026-169 under a test key, written after the release vectors.
pub fn edge() -> Vec<Vector> {
    group(true)
}

fn group(edge: bool) -> Vec<Vector> {
    let (mut out, mut cur, mut in_edge) = (Vec::new(), None::<Vector>, false);
    for line in VECTORS.lines().map(str::trim) {
        in_edge |= line.starts_with("\"ed25519_edge\"");
        let Some((k, val)) = line.split_once("\": ") else {
            if line.starts_with('}') {
                out.extend(cur.take().filter(|v| !v.scheme.is_empty() && in_edge == edge));
            }
            if line == "{" {
                cur = Some(Vector::default());
            }
            continue;
        };
        let Some(v) = cur.as_mut() else { continue };
        let text = val.trim_end_matches(',').trim_matches('"');
        match k.trim_start_matches('"') {
            "name" => v.name = text.into(),
            "scheme" => v.scheme = text.into(),
            "key" => v.key = hex(text),
            "message" => v.message = hex(text),
            "signature" => v.signature = hex(text),
            "expect" => v.expect = text == "true",
            _ => {}
        }
    }
    out
}

fn hex(text: &str) -> Vec<u8> {
    let digit = |c: u8| (c as char).to_digit(16).expect("hex digit") as u8;
    text.as_bytes().chunks(2).map(|p| digit(p[0]) << 4 | digit(p[1])).collect()
}
