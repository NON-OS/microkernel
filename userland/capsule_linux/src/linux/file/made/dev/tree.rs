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

//! /the seven devices of dev with major and minor from devices.txt, the fd, stdin, stdout and
//! stderr links, and `node` resolving names under /dev, shm and pts included.

/* /dev names and what each is. */

use alloc::vec::Vec;

use super::super::synth::Node;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dev {
    Null,
    Zero,
    Full,
    Random,
    Urandom,
    Tty,
    /* A new pseudo-terminal master, and the slaves open now (linux::pty). */
    Ptmx,
    Pts(u32),
}

/* Name, device, major and minor, from Linux Documentation/admin-guide/devices.txt. */
pub(super) const DEVICES: [(&[u8], Dev, u32, u32); 7] = [
    (b"null", Dev::Null, 1, 3),
    (b"zero", Dev::Zero, 1, 5),
    (b"full", Dev::Full, 1, 7),
    (b"random", Dev::Random, 1, 8),
    (b"urandom", Dev::Urandom, 1, 9),
    (b"tty", Dev::Tty, 5, 0),
    (b"ptmx", Dev::Ptmx, 5, 2),
];

/* the links of udev, which a shell /dev/stdin redirection opens. */
const LINKS: [(&[u8], &[u8]); 4] = [
    (b"fd", b"/proc/self/fd"),
    (b"stdin", b"/proc/self/fd/0"),
    (b"stdout", b"/proc/self/fd/1"),
    (b"stderr", b"/proc/self/fd/2"),
];

pub fn node(rest: &[&[u8]]) -> Option<Node> {
    match rest {
        [] => {
            let mut names: Vec<Vec<u8>> = DEVICES.iter().map(|d| d.0.to_vec()).collect();
            names.extend(LINKS.iter().map(|l| l.0.to_vec()));
            names.extend([b"shm".to_vec(), b"pts".to_vec()]);
            Some(Node::Dir(names))
        }
        [b"pts", tail @ ..] => super::number::pts(tail),
        [name] => DEVICES
            .iter()
            .find(|d| d.0 == *name)
            .map(|d| Node::Dev(d.1))
            .or_else(|| LINKS.iter().find(|l| l.0 == *name).map(|l| Node::Link(l.1.to_vec()))),
        _ => None,
    }
}
