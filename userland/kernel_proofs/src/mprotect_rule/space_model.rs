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

//! Callers of the lock of an address space (space_lock.rs), every
//! interleaving of their steps: each claims the slot of its ASID through
//! the kernel table (space_claims.rs), draws a number on that slot, waits
//! for it, holds the lock, lets go and releases the slot. The model notes a
//! caller that waits on a caller of another space, two holders of one
//! space at once, and a run in which no caller can step and some are not
//! done. `Pick::Stripe` is the lock as it was: the slot of an ASID modulo
//! the slots, with no claim.

use std::collections::HashSet;

use super::super::space_claims::Claims;

/// Slots in the model, as SLOTS is MAX_CPUS in the kernel.
pub(super) const N: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Pick {
    Claim,
    Stripe,
}

/// What the runs of the model came to.
#[derive(Default, PartialEq, Eq, Debug)]
pub(super) struct Seen {
    /// A caller waited on a caller of another space.
    pub(super) crossed: bool,
    /// Two callers of one space held its lock at once.
    pub(super) shared: bool,
    /// No caller could step and some were not done.
    pub(super) stuck: bool,
    /// A caller found no slot free.
    pub(super) no_slot: bool,
}

/// Where a caller is: 0 to claim, 1 to draw, 2 waiting, 3 holding, 4 let
/// go with its slot still claimed, 5 done.
#[derive(Clone, PartialEq, Eq, Hash)]
struct State {
    claims: Claims<N>,
    next: [u32; N],
    serving: [u32; N],
    at: Vec<u8>,
    slot: Vec<usize>,
    number: Vec<u32>,
}

/// Every interleaving of one call of each of `asids`, slots picked by `pick`.
pub(super) fn run(asids: &[u32], pick: Pick) -> Seen {
    let n = asids.len();
    let s = State {
        claims: Claims::new(),
        next: [0; N],
        serving: [0; N],
        at: vec![0; n],
        slot: vec![0; n],
        number: vec![0; n],
    };
    let mut seen = Seen::default();
    explore(asids, pick, s, &mut seen, &mut HashSet::new());
    seen
}

fn explore(asids: &[u32], pick: Pick, s: State, seen: &mut Seen, done: &mut HashSet<State>) {
    if !done.insert(s.clone()) {
        return;
    }
    let holders: Vec<usize> = (0..asids.len()).filter(|&t| s.at[t] == 3).collect();
    seen.shared |= holders.iter().any(|&a| holders.iter().any(|&b| a < b && asids[a] == asids[b]));
    for t in (0..asids.len()).filter(|&t| s.at[t] == 2 && s.serving[s.slot[t]] != s.number[t]) {
        let ahead = (0..asids.len()).filter(|&u| {
            (s.at[u] == 2 || s.at[u] == 3) && s.slot[u] == s.slot[t] && s.number[u] < s.number[t]
        });
        seen.crossed |= ahead.into_iter().any(|u| asids[u] != asids[t]);
    }
    let mut stepped = false;
    for t in 0..asids.len() {
        if pick == Pick::Claim && s.at[t] == 0 {
            seen.no_slot |= s.claims.clone().claim(asids[t]).is_none();
        }
        if let Some(n) = step(asids, pick, &s, t) {
            stepped = true;
            explore(asids, pick, n, seen, done);
        }
    }
    seen.stuck |= !stepped && s.at.iter().any(|&a| a != 5);
}

fn step(asids: &[u32], pick: Pick, s: &State, t: usize) -> Option<State> {
    let (mut n, slot) = (s.clone(), s.slot[t]);
    match s.at[t] {
        0 if pick == Pick::Stripe => n.slot[t] = asids[t] as usize % N,
        0 => {
            n.slot[t] = n.claims.claim(asids[t])?;
        }
        1 => (n.number[t], n.next[slot]) = (s.next[slot], s.next[slot] + 1),
        2 if s.serving[slot] != s.number[t] => return None,
        2 => {}
        3 => n.serving[slot] += 1,
        4 if pick == Pick::Claim => n.claims.release(slot),
        4 => {}
        _ => return None,
    }
    n.at[t] += 1;
    Some(n)
}
