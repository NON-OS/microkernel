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

//! MkMprotect, MkMunmap and MkMmap on one page, every interleaving of their
//! steps, with and without the lock of the address space (space_lock.rs).
//! Never allowed: a runnable page whose frame was written at run time, or a
//! write to a frame another CPU may still run through a stale entry.

/// Check: the test of MkMprotect (present; executable now when execute is
/// asked, not when write is), which notes the frame judged. Apply: the leaf
/// changed, frame kept. Judged: Apply only on the frame the check noted, as
/// reprotect_in_asid takes it; on another the call stops. Round: every
/// other CPU drops its entry. Unmap: MkMunmap, leaf and frame gone after
/// its own round. MapRw: MkMmap fixed, a fresh frame where none is. MapRx:
/// MkMmap PROT_EXEC, a fresh zeroed frame where none is. Rollback: a failed
/// MkMmap unmaps the page it mapped. Write: the program writes the leaf.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Step {
    Lock,
    Unlock,
    Check { exec: bool, write: bool },
    Apply { exec: bool, write: bool },
    Judged { exec: bool, write: bool },
    Round,
    Unmap,
    MapRw,
    MapRx,
    Rollback,
    Write,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Leaf {
    pub(super) exec: bool,
    pub(super) write: bool,
    pub(super) frame: usize,
}

#[derive(Clone, Debug)]
pub(super) struct State {
    pub(super) lock: Option<usize>,
    pub(super) leaf: Option<Leaf>,
    pub(super) written: [bool; 4],
    pub(super) next_frame: usize,
    /// The entry another CPU holds for the page until a round.
    pub(super) stale: Option<Leaf>,
    /// A CPU ran bytes written at run time.
    pub(super) ran_written: bool,
    pub(super) at: Vec<usize>,
    pub(super) refused: Vec<bool>,
    /// The frame the check of each thread judged.
    pub(super) judged: Vec<Option<usize>>,
}

/// Whether any interleaving of `threads`, from a page mapped `start` and
/// cached so by another CPU, reaches a state the kernel must never allow.
pub(super) fn bad_reachable(threads: &[&[Step]], start: (bool, bool)) -> bool {
    bad_reachable_from(threads, Some(start))
}

/// As `bad_reachable`, from a page mapped `start`, or from no page at all.
pub(super) fn bad_reachable_from(threads: &[&[Step]], start: Option<(bool, bool)>) -> bool {
    let leaf = start.map(|(exec, write)| Leaf { exec, write, frame: 0 });
    let n = threads.len();
    let s = State {
        lock: None,
        leaf,
        written: [false; 4],
        next_frame: 1,
        stale: leaf,
        ran_written: false,
        at: vec![0; n],
        refused: vec![false; n],
        judged: vec![None; n],
    };
    explore(threads, s)
}

fn bad(s: &State) -> bool {
    s.ran_written || s.leaf.is_some_and(|l| l.exec && s.written[l.frame])
}

fn explore(threads: &[&[Step]], s: State) -> bool {
    if bad(&s) {
        return true;
    }
    (0..threads.len()).any(|t| match super::model_step::next(threads, &s, t) {
        Some(n) => explore(threads, n),
        None => false,
    })
}
