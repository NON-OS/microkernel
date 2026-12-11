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

//! A heap above one piece is mapped in pieces of PIECE that meet end to end,
//! and one that does not meet, or does not map, leaves nothing mapped.

use super::span::{last_refusal, map, piece, Refusal, PIECE};
use crate::mem::{calls, reset};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Hold the process-wide refusal record until the diagnostic has been checked.
pub(super) fn guard_refusal() -> MutexGuard<'static, ()> {
    static REFUSAL_LOCK: Mutex<()> = Mutex::new(());
    REFUSAL_LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

const GIB: usize = 1 << 30;
const BASE: usize = 0x8000_0000;
const ENOMEM: isize = -12;
/// Read and write, private and anonymous, no file: the arguments of every piece.
const PIECE_ARGS: (i32, i32, i32, i64) = (0x3, 0x22, -1, 0);

#[test]
fn the_provers_heap_is_pieces_that_meet() {
    reset(BASE, None, None);
    assert_eq!(map(2816 << 20).map(|p| p as usize), Some(BASE));
    let (maps, unmapped) = calls();
    let lens: Vec<usize> = maps.iter().map(|m| m.1).collect();
    let whole = (2816 << 20) / PIECE;
    let mut want = vec![PIECE; whole];
    if (2816 << 20) % PIECE != 0 {
        want.push((2816 << 20) % PIECE);
    }
    assert_eq!((lens, unmapped), (want, Vec::new()));
    assert!(maps
        .iter()
        .all(|&(addr, _, p, f, fd, off)| addr == 0 && (p, f, fd, off) == PIECE_ARGS));
}

#[test]
fn a_piece_that_does_not_meet_the_last_undoes_them_all() {
    let _guard = guard_refusal();
    reset(BASE, None, Some(3));
    assert!(map(2816 << 20).is_none());
    let late = BASE + 2 * PIECE + 4096;
    assert_eq!(last_refusal(), Some(Refusal { mapped: 2, wanted: 44, returned: late as i64 }));
    assert_eq!(calls().1, vec![(late, PIECE), (BASE, PIECE), (BASE + PIECE, PIECE)]);
}

#[test]
fn a_piece_that_does_not_map_undoes_those_before_it() {
    let _guard = guard_refusal();
    reset(BASE, Some((2, ENOMEM)), None);
    assert!(map(2816 << 20).is_none());
    assert_eq!(calls().1, vec![(BASE, PIECE)]);
    assert_eq!(last_refusal(), Some(Refusal { mapped: 1, wanted: 44, returned: ENOMEM as i64 }));
    reset(BASE, Some((3, 0)), None);
    assert!(map(3 * GIB).is_none(), "a null third piece");
    assert_eq!(calls().1, vec![(BASE, PIECE), (BASE + PIECE, PIECE)]);
    reset(BASE, Some((1, ENOMEM)), None);
    assert!(map(2816 << 20).is_none());
    assert_eq!(calls(), (vec![(0, PIECE, 0x3, 0x22, -1, 0)], Vec::new()));
}

#[test]
fn a_growth_piece_returns_only_a_user_mapping() {
    reset(BASE, None, None);
    assert_eq!(piece(4096).map(|p| p as usize), Some(BASE));
    assert_eq!(calls(), (vec![(0, 4096, 0x3, 0x22, -1, 0)], Vec::new()));
    for answer in [ENOMEM, 0, 0x8000_0000_0000] {
        reset(BASE, Some((1, answer)), None);
        assert!(piece(4096).is_none());
    }
}
