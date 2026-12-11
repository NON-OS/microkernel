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

//! The name an agent is allowed and refused under: its run graph and its
//! task, so two runs or two tasks never share an allowance.

use agent_graph::hash::digest;

const AGENT_CONTEXT: &[u8] = b"NONOS.forge.agent.v1";

pub fn agent_id(graph_hash: &[u8; 32], task: u16) -> [u8; 32] {
    digest(&[AGENT_CONTEXT, graph_hash, &task.to_be_bytes()])
}
