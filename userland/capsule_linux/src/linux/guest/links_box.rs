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

//! An image's own programs, in its own run. A program an image carries at a
//! path the NONOS image's own Linux tree already holds (/usr/bin/python3 as
//! a link to python3.14, /usr/bin/make) cannot take that path: the install
//! refuses any member that would (install/member/image.rs), so the image
//! keeps it under BOX instead, at the same path below it. In a run of that
//! image, and only there, the path links to the kept one, so the image's
//! python3 and make win over the tree's for its programs and scripts, and
//! every other run still meets the tree's own. Only programs, in the
//! directories a PATH or a `#!` line names: no data file of the tree, its
//! passwd or its certificates among them, is ever stood in for. Pure.

use alloc::vec::Vec;

/// Where an image keeps its programs the tree already holds.
pub const BOX: &[u8] = b"/usr/lib/nonos-box";

/// The directories a program is named in.
const BINS: [&[u8]; 4] = [b"/bin/", b"/sbin/", b"/usr/bin/", b"/usr/sbin/"];

/// For each path in `held`, the box paths the running packages hold, the
/// path in the tree it stands for and itself, as a link: only a program,
/// a name straight in one of BINS; any other held path is passed over.
pub fn overlay(held: &[Vec<u8>]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let program = |rest: &[u8]| {
        BINS.iter().any(|b| {
            rest.len() > b.len() && rest.starts_with(b) && !rest[b.len()..].contains(&b'/')
        })
    };
    held.iter()
        .filter_map(|at| Some((at.strip_prefix(BOX)?, at)))
        .filter(|(rest, _)| program(rest))
        .map(|(rest, at)| (rest.to_vec(), at.clone()))
        .collect()
}
