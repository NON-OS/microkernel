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

//! The reply of OP_STORE_KEPT read back: the names of a folder's files the
//! disk keeps, and how each stands. Pure, so the host proofs read it too.

use alloc::vec::Vec;

/// How a file the disk keeps stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeptAs {
    /// The disk keeps the file as it is now.
    Same,
    /// The disk keeps other bytes: a power off brings those back.
    Older,
}

/// The names a reply of OP_STORE_KEPT gives, up to the first entry it cuts
/// short or does not know.
pub fn kept_body(mut body: &[u8]) -> Vec<(Vec<u8>, KeptAs)> {
    let mut out = Vec::new();
    while let [how, len, rest @ ..] = body {
        let len = usize::from(*len);
        let (Some(name), Some(how)) = (rest.get(..len), kept_as(*how)) else {
            break;
        };
        if name.is_empty() {
            break;
        }
        out.push((name.to_vec(), how));
        body = &rest[len..];
    }
    out
}

fn kept_as(byte: u8) -> Option<KeptAs> {
    match byte {
        1 => Some(KeptAs::Same),
        2 => Some(KeptAs::Older),
        _ => None,
    }
}
