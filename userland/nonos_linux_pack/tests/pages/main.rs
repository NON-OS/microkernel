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

//! Version 2: the bytes of each file start on a page, one digest a page sits in
//! the head (so the trailer over the head binds it), and a page is served
//! only as its digest. Version 1 packs still read.

#[path = "../common/mod.rs"]
mod common;

mod layout;
mod refusals;
mod versions;

use common::{src, vimish};
use nonos_linux_pack::{Kind, Pack, Refused, Source, PAGE};

/// 3.5 pages, the bytes of each page different from those of every other.
fn big() -> Vec<u8> {
    (0..PAGE * 7 / 2).map(|i| (i / PAGE * 31 + i % 251) as u8).collect()
}

fn with_big(b: &[u8]) -> Vec<Source<'_>> {
    let mut s = vimish();
    s.push(src("usr/lib/libbig.so", Kind::File, false, b));
    s.push(src("usr/lib/libtwin.so", Kind::File, false, b));
    s
}

fn served(p: &Pack<'_>, name: &[u8]) -> Vec<Result<Vec<u8>, Refused>> {
    let e = p.find(name).unwrap();
    (0..e.pages.len()).map(|n| p.page(&e, n).map(|b| b.to_vec())).collect()
}
