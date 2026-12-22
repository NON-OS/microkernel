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

//! One step of the net_listen target: an operation on the table and the same
//! operation on the model, their answers compared.

use crate::model::{handle_of, slot, Model, B, N};
use crate::table::{Listeners, Refusal, LISTENER_BASE};

/// Applies `op` (kind, handle, owner) to `t` and to `m`; `next` names the
/// next socket a step hands out.
pub fn step(t: &mut Listeners<u16, N, B>, m: &mut Model, op: &[u8], next: &mut u16) {
    let (handle, owner) = (handle_of(op[1]), u32::from(op[2] % 3) + 1);
    let mine = slot(handle).filter(|&at| m[at].as_ref().is_some_and(|e| e.0 == owner));
    match op[0] % 7 {
        0 => {
            let port = u16::from(op[1] % 6);
            let got = t.open(owner, port, *next);
            let want = if m.iter().flatten().any(|e| e.1 == port) {
                Err(Refusal::PortInUse)
            } else if let Some(at) = m.iter().position(|s| s.is_none()) {
                m[at] = Some((owner, port, *next, Vec::new()));
                Ok(LISTENER_BASE + at as u32 + 1)
            } else {
                Err(Refusal::Full)
            };
            assert_eq!(got, want);
            *next += 1;
        }
        1 => {
            let got = t.close(handle, owner);
            let want = mine.and_then(|at| m[at].take());
            let want = want.map(|e| core::iter::once(e.2).chain(e.3).collect::<Vec<_>>());
            assert_eq!(got, want);
        }
        2 => {
            let pushed = t.get_mut(handle, owner).map(|l| l.push(*next));
            let want = mine.map(|at| {
                let q = &mut m[at].as_mut().unwrap().3;
                let room = q.len() < B;
                if room {
                    q.push(*next);
                }
                room
            });
            assert_eq!(pushed, want);
            *next += 1;
        }
        3 | 4 => {
            let ready = |h: u16| (h ^ u16::from(op[2])) % 3 == 0;
            let got = t.get_mut(handle, owner).map(|l| l.take(ready));
            let want = mine.map(|at| {
                let q = &mut m[at].as_mut().unwrap().3;
                q.iter().position(|&h| ready(h)).map(|i| q.remove(i))
            });
            assert_eq!(got, want);
            if let (Some(Some(h)), 4) = (got, op[0] % 7) {
                let back = t.get_mut(handle, owner).map(|l| l.restore(h));
                assert_eq!(back, Some(true), "a taken connection always fits back");
                m[mine.unwrap()].as_mut().unwrap().3.insert(0, h);
            }
        }
        5 => {
            let dead = u32::from(op[1] % 4);
            let mut got = t.take_ended(|o| o != dead);
            let gone = m.iter_mut().filter(|s| s.as_ref().is_some_and(|e| e.0 == dead));
            let mut want: Vec<u16> = gone
                .flat_map(|s| s.take().map(|e| core::iter::once(e.2).chain(e.3)))
                .flatten()
                .collect();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want);
        }
        _ => {
            let keep = |h: u16| h % 2 == u16::from(op[2] % 2);
            let got = t.get_mut(handle, owner).map(|l| l.drop_queued(keep));
            let want = mine.map(|at| {
                let q = &mut m[at].as_mut().unwrap().3;
                let (kept, gone) = q.iter().partition(|&&h| keep(h));
                *q = kept;
                gone
            });
            assert_eq!(got, want);
        }
    }
}
