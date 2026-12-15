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

use super::again::{RETOLD, SAME, STILL};
use super::config::Config;
use crate::agents::SECOND;
use crate::engine::Message;
use agent_graph::Role;

/// How warm the answers of an attempt are sampled: the first cold, a retry warm,
/// and hotter once the task has made a change it already failed with, since
/// a small model asked again at the same warmth tends to give the same code
/// (bench9 08-reverse-lines, one script three times at 0.7). The seed
/// still makes each answer repeatable.
pub fn heat(attempt: u16, repeats: u8) -> u32 {
    match (attempt, repeats) {
        (1, _) => 0,
        (_, 0) => 700,
        _ => 1000,
    }
}

/// The model `role` is asked of: the larger coder `coder_up` names, where
/// there is one, for a coder stuck on its failure, by a change it already
/// failed with (`repeats`) or by being told the error is the one before
/// (`SAME` in its `messages`) or by being told a note it was told before
/// (`RETOLD`) or that an attempt before was (`STILL`), and for a reviewer asked to judge the
/// rejection of a change its sealed tests passed (`SECOND`); else the
/// model of the role.
pub fn asked_of<'a>(cfg: &'a Config, role: Role, repeats: u8, messages: &[Message]) -> &'a str {
    let stuck = repeats > 0
        || messages.iter().any(|m| [SAME, RETOLD, STILL].iter().any(|s| m.text.contains(s)));
    match (&cfg.coder_up, role) {
        (Some(up), Role::Coder) if stuck => up,
        (Some(up), Role::Reviewer) if messages.iter().any(|m| m.text.contains(SECOND)) => up,
        _ => &cfg.models[role as usize],
    }
}
