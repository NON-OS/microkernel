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

//! The body of a feed record: its fields in the order of the table (abi/event_log_agents.toml).

use alloc::vec::Vec;

use super::body::Body;
use super::feed::Feed;

impl Feed {
    /// The body of the record, its fields in the order of the table.
    pub fn body(&self) -> Vec<u8> {
        let b = Body::default();
        match self {
            Feed::Agent { agent, role, engine, model, adapter, boxed, spend_limit, name } => b
                .u16(*agent)
                .u8(*role)
                .u8(*engine)
                .bytes(model)
                .bytes(adapter)
                .bytes(boxed)
                .u128(*spend_limit)
                .text(name),
            Feed::Plan { tasks, planned, graph, seal_root, goal } => {
                b.u16(*tasks).flag(*planned).bytes(graph).bytes(seal_root).text(goal)
            }
            Feed::Attempt { task, agent, attempt, base } => {
                b.u32(*task).u16(*agent).u16(*attempt).bytes(base)
            }
            Feed::Tokens { task, agent, role, attempt, session, first, last, text } => b
                .u32(*task)
                .u16(*agent)
                .u8(*role)
                .u16(*attempt)
                .u64(*session)
                .flag(*first)
                .flag(*last)
                .text(text),
            Feed::Writing { task, agent, attempt, path } => {
                b.u32(*task).u16(*agent).u16(*attempt).text(path)
            }
            Feed::Landed { task, agent, attempt, files, added, removed, diff, tree } => b
                .u32(*task)
                .u16(*agent)
                .u16(*attempt)
                .u16(*files)
                .u32(*added)
                .u32(*removed)
                .bytes(diff)
                .bytes(tree),
            Feed::Review { task, agent, attempt, verdict, reason } => {
                b.u32(*task).u16(*agent).u16(*attempt).u8(*verdict).text(reason)
            }
            Feed::Spend { task, agent, tokens, wall_ms, nox } => {
                b.u32(*task).u16(*agent).u64(*tokens).u64(*wall_ms).u128(*nox)
            }
            Feed::Refused { task, agent, attempt, what, path, reason } => {
                b.u32(*task).u16(*agent).u16(*attempt).u8(*what).text(path).text(reason)
            }
            Feed::PlanTask { task, parent, role, title } => {
                b.u32(*task).u32(*parent).u8(*role).text(title)
            }
            Feed::TestCase { task, attempt, sealed, result, duration_ms, name } => {
                b.u32(*task).u16(*attempt).flag(*sealed).u8(*result).u32(*duration_ms).text(name)
            }
        }
        .0
    }
}
