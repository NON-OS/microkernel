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

//! Membership chain openings and boundary pins.

use alloc::vec;
use alloc::vec::Vec;
use stark_proofs::crypto::stark::air::{MultiMembership, Opening, RATE};
use stark_proofs::crypto::stark::field::Fp;

use crate::domain::LEAF_DOMAIN;
use crate::native::words_of;
use crate::params::{hasher, LOG_ROUNDS};
use crate::witness::{Path, Slot};

const ROUNDS: usize = 1 << LOG_ROUNDS;

/// A chain whose first compression is pinned at row 0 and whose walked digest
/// is pinned to `root` at the row following the checkpoint.
pub(super) fn chain(opening: Opening, pins: &[(usize, Fp)], root: [Fp; RATE]) -> MultiMembership {
    let depth = opening.siblings.len();
    let mut bound: Vec<(usize, usize, Fp)> = pins.iter().map(|&(c, v)| (c, 0, v)).collect();
    bound.extend(root.iter().enumerate().map(|(c, r)| (c, depth * ROUNDS, *r)));
    MultiMembership::new_witness_bound(hasher(), LOG_ROUNDS, vec![opening], bound).with_split()
}

pub(super) fn opening(
    head: [Fp; RATE],
    first: [Fp; RATE],
    path: &Path,
    root: [Fp; RATE],
) -> Opening {
    let mut siblings = Vec::with_capacity(1 + path.siblings.len());
    siblings.push(first);
    siblings.extend_from_slice(&path.siblings);
    let mut directions = Vec::with_capacity(1 + path.right.len());
    directions.push(false);
    directions.extend_from_slice(&path.right);
    Opening { leaf: head, root, siblings, directions }
}

pub(super) fn blank(depth: usize) -> Path {
    Path { siblings: vec![[Fp::ZERO; RATE]; depth], right: vec![false; depth] }
}

pub(super) fn slot_chain(
    kind: u64,
    written: u64,
    slot: Option<&Slot>,
    depth: usize,
    root: [Fp; RATE],
) -> Option<MultiMembership> {
    let dom = Fp::from_u64(LEAF_DOMAIN);
    let k = Fp::from_u64(kind);
    let wk = Fp::from_u64(written);
    let (d, path) = match slot {
        Some(s) if s.path.siblings.len() == depth && s.path.right.len() == depth => {
            (words_of(&s.digest), s.path.clone())
        }
        Some(_) => return None,
        None => ([Fp::ZERO; RATE], blank(depth)),
    };
    let s1 = Fp::from_u64(u64::from(path.slot()?) + 1);
    let o = opening([dom, d[0], d[1], d[2]], [d[3], wk, s1, Fp::ZERO], &path, root);
    Some(chain(o, &[(0, dom), (5, k), (7, Fp::ZERO)], root))
}
