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

//! Every message written is read back as it was, and every malformed one is
//! refused whole, never read short.

extern crate std;
use std::vec;
use std::vec::Vec;

use crate::*;

mod bounds;
mod edges;
mod launch_tests;
mod list_refusals;
mod list_tests;
mod mangled;
mod refused_push;

pub(super) fn list(generation: u32, entries: &[Entry]) -> Vec<u8> {
    let mut out = vec![0u8; LIST_REPLY_MAX];
    let mut w = ListWriter::new(&mut out, generation).unwrap();
    for e in entries {
        w.push(*e).unwrap();
    }
    let n = w.finish();
    out.truncate(n);
    out
}

pub(super) const CALC: Entry = Entry { kind: Kind::App, open: false, label: b"Calculator" };
pub(super) const TERM: Entry = Entry { kind: Kind::App, open: true, label: b"Terminal" };
pub(super) const VIEWER: Entry = Entry { kind: Kind::App, open: false, label: b"Image Viewer" };
pub(super) const GREX: Entry = Entry { kind: Kind::Tool, open: false, label: b"grex" };
pub(super) const AGE: Entry = Entry { kind: Kind::Installed, open: false, label: b"linux-age" };
