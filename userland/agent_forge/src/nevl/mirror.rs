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

//! The NTGE events of a run as NEVL records. Most map one to one; a test
//! run time and the writes a box refused are gathered from the events of
//! the attempt they belong to, so `Mirror` keeps them until the attempt is
//! tested.

use std::io;

use agent_graph::event::{Event, Record};
use agent_graph::Graph;

use super::tested::tested;
use super::writer::Nevl;
use nonos_agentfeed::Body;

const TASK_OPEN: u16 = 0x0101;
const TASK_CLOSE: u16 = 0x0102;
const TEST_SEALED: u16 = 0x0202;
const WALLET: u16 = 0x0601;
const SEALED_APPROVAL: u16 = 0x0702;

/// The parent of a task when it has none: The task numbers of NEVL are u32.
const NO_PARENT: u32 = u32::MAX;

/// What the attempt under way has gathered.
#[derive(Default)]
pub struct Mirror {
    /// The wall time of each test run in the box, in order.
    pub(super) runs_ms: Vec<u64>,
    pub(super) refused_writes: u32,
}

pub fn mirror(
    log: &mut Nevl,
    m: &mut Mirror,
    g: &Graph,
    project: &str,
    boxes: &[([u8; 32], String)],
    r: &Record,
) -> io::Result<()> {
    let task = u32::from(r.task);
    let agent = r.task;
    let t = g.task(r.task);
    match &r.event {
        Event::Sealed { root } => {
            log.append(TEST_SEALED, &Body::default().bytes(root).text(project).0)
        }
        Event::Approved { root, .. } => {
            log.append(SEALED_APPROVAL, &Body::default().flag(true).bytes(root).text(project).0)
        }
        Event::Attempt { .. } => {
            *m = Mirror::default();
            match (r.attempt, t) {
                (1, Some(t)) => {
                    let parent = t.after.first().map_or(NO_PARENT, |d| u32::from(*d));
                    let title = String::from_utf8_lossy(&t.title);
                    log.append(
                        TASK_OPEN,
                        &Body::default().u32(task).u16(agent).u8(1).u32(parent).text(&title).0,
                    )
                }
                _ => Ok(()),
            }
        }
        Event::Refused { .. } => {
            m.refused_writes += 1;
            Ok(())
        }
        Event::Used { tokens: 0, wall_ms } => {
            m.runs_ms.push(*wall_ms);
            Ok(())
        }
        Event::Tested { sealed_passed, sealed_failed, added_passed, added_failed, .. } => {
            let counts = [*sealed_passed, *sealed_failed, *added_passed, *added_failed];
            tested(log, m, task, boxes.get(usize::from(r.task)), counts)
        }
        Event::Merged { .. } => {
            log.append(TASK_CLOSE, &Body::default().u32(task).u16(agent).u8(0).0)
        }
        Event::Exhausted { .. } => {
            log.append(TASK_CLOSE, &Body::default().u32(task).u16(agent).u8(1).0)
        }
        Event::Blocked { .. } => {
            log.append(TASK_CLOSE, &Body::default().u32(task).u16(agent).u8(2).0)
        }
        Event::Spend { amount, recipient, granted: true } => {
            let memo = format!(
                "agent of task {}",
                t.map_or("?".into(), |t| String::from_utf8_lossy(&t.id).into_owned())
            );
            log.append(
                WALLET,
                &Body::default()
                    .u8(1)
                    .u128(u128::from(*amount))
                    .bytes(recipient)
                    .bytes(&[0; 32])
                    .text(&memo)
                    .0,
            )
        }
        _ => Ok(()),
    }
}
