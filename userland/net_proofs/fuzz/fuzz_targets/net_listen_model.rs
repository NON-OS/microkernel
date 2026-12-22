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

//! The plain model the net_listen target holds the listener table to, and
//! the check of the table against it after every step.

use crate::table::{Listeners, LISTENER_BASE};

pub const N: usize = 4;
pub const B: usize = 4;

/// What the table should hold: per slot, its owner pid, the port, the listening
/// socket and the queue oldest first.
pub type Model = [Option<(u32, u16, u16, Vec<u16>)>; N];

pub fn handle_of(b: u8) -> u32 {
    match b % 8 {
        0 => 0,
        1 => 1,
        2 => LISTENER_BASE,
        3 => LISTENER_BASE + N as u32 + 1,
        _ => LISTENER_BASE + u32::from(b % 8 - 3),
    }
}

pub fn slot(handle: u32) -> Option<usize> {
    let at = handle.checked_sub(LISTENER_BASE + 1)? as usize;
    (at < N).then_some(at)
}

pub fn check(t: &mut Listeners<u16, N, B>, m: &Model, ready: impl Fn(u16) -> bool) {
    let mut seen = Vec::new();
    let mut count = 0;
    t.for_each_mut(|_| count += 1);
    assert_eq!(count, m.iter().flatten().count());
    for at in 0..N {
        let handle = LISTENER_BASE + at as u32 + 1;
        assert!(Listeners::<u16, N, B>::is_listener(handle));
        for owner in 1..=3 {
            let got = t.get_mut(handle, owner).map(|l| (l.port, l.all_sockets()));
            let want = m[at].as_ref().filter(|e| e.0 == owner).map(|e| {
                let mut all = vec![e.2];
                all.extend(&e.3);
                (e.1, all)
            });
            assert_eq!(got, want, "slot {at} owner {owner}");
            let any = t.get_mut(handle, owner).map(|l| l.any_ready(&ready));
            let want =
                m[at].as_ref().filter(|e| e.0 == owner).map(|e| e.3.iter().any(|&h| ready(h)));
            assert_eq!(any, want, "slot {at} owner {owner}");
        }
        if let Some(e) = &m[at] {
            assert!(e.3.len() <= B);
            seen.push(e.2);
            seen.extend(&e.3);
        }
    }
    let n = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), n, "a socket held twice");
    assert_eq!(t.any(), m.iter().any(|s| s.is_some()));
    for h in [0, 1, LISTENER_BASE, LISTENER_BASE + N as u32 + 1, u32::MAX] {
        assert!(!Listeners::<u16, N, B>::is_listener(h), "{h:#x}");
    }
}
