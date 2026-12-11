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

//! An event from its kind and body, refusing a body of the wrong length or a
//! code the table does not have.

use super::codes::{Spent, Verdict, What, Why};
use super::kind::Event;
use crate::graph::Unit;

/// The bytes of a body, taken from the front.
struct Body<'a>(&'a [u8]);

impl Body<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], &'static str> {
        let head: [u8; N] =
            self.0.get(..N).and_then(|h| h.try_into().ok()).ok_or("an event body is too short")?;
        self.0 = &self.0[N..];
        Ok(head)
    }

    fn hash(&mut self) -> Result<[u8; 32], &'static str> {
        self.take::<32>()
    }

    fn byte(&mut self) -> Result<u8, &'static str> {
        Ok(self.take::<1>()?[0])
    }

    fn u16(&mut self) -> Result<u16, &'static str> {
        Ok(u16::from_be_bytes(self.take()?))
    }

    fn u64(&mut self) -> Result<u64, &'static str> {
        Ok(u64::from_be_bytes(self.take()?))
    }
}

pub fn event(kind: u8, bytes: &[u8]) -> Result<Event, &'static str> {
    let mut b = Body(bytes);
    let e = match kind {
        1 => Event::Sealed { root: b.hash()? },
        2 => Event::Approved { root: b.hash()?, key: b.hash()? },
        3 => Event::Ready,
        4 => Event::Attempt { base: b.hash()?, box_hash: b.hash()? },
        5 => {
            let what = match b.byte()? {
                1 => What::Write,
                2 => What::Network,
                3 => What::Exec,
                4 => What::Other,
                _ => return Err("a refused event names write, network, exec or other"),
            };
            let path = core::mem::take(&mut b.0).to_vec();
            if path.len() > 255 {
                return Err("a refused event's path is at most 255 bytes");
            }
            Event::Refused { what, path }
        }
        6 => Event::Tested {
            tree: b.hash()?,
            sealed_passed: b.u16()?,
            sealed_failed: b.u16()?,
            added_passed: b.u16()?,
            added_failed: b.u16()?,
        },
        7 => {
            let diff = b.hash()?;
            let verdict = match b.byte()? {
                1 => Verdict::Approve,
                2 => Verdict::Reject,
                _ => return Err("a verdict is approve or reject"),
            };
            Event::Reviewed { diff, verdict }
        }
        8 => Event::Merged { tree: b.hash()? },
        9 => {
            let tree = b.hash()?;
            let why = match b.byte()? {
                1 => Why::Red,
                2 => Why::Rejected,
                3 => Why::Outside,
                4 => Why::Stuck,
                _ => return Err("a rewind is red, rejected, outside or stuck"),
            };
            Event::Rewound { tree, why }
        }
        10 => Event::Repeat { diff: b.hash()? },
        11 => {
            let code = b.byte()?;
            let spent = match code {
                5 => Spent::Loop,
                _ => Spent::Unit(
                    Unit::from_code(code)
                        .ok_or("an exhausted event names a unit or the loop guard")?,
                ),
            };
            Event::Exhausted { spent }
        }
        12 => Event::Blocked { dep: b.u16()? },
        13 => {
            let (amount, recipient) = (b.u64()?, b.hash()?);
            let granted = match b.byte()? {
                1 => true,
                2 => false,
                _ => return Err("a spend is granted or refused"),
            };
            Event::Spend { amount, recipient, granted }
        }
        14 => Event::Used { tokens: b.u64()?, wall_ms: b.u64()? },
        15 => Event::Example { hash: b.hash()? },
        16 => Event::Shipped { tree: b.hash()?, package: b.hash()? },
        _ => return Err("the event kind is not one NTGE v1 has"),
    };
    match b.0.is_empty() {
        true => Ok(e),
        false => Err("an event body is too long"),
    }
}
