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
//! The hand of the owner in Command: halting the picked agent, or setting a
//! halted one back to its task, and approving or refusing the sealed suite
//! that has waited longest. Each is a record in the log of the city, so the
//! city shows it the way it shows everything else, and the recorder keeps
//! it.

use nonos_eventlog::{Command, CommandOp, Event, SealedApproval};

use super::app::CityApp;

pub fn toggle(app: &mut CityApp) {
    let Some(agent) = app.tape.head().agents.get(app.hud.picked) else { return };
    let (op, task) = match (agent.halted, agent.task) {
        (false, task) => (CommandOp::Halt, task.unwrap_or(0)),
        (true, Some(task)) => (CommandOp::Assign, task),
        (true, None) => return,
    };
    let command = Command { op, agent: agent.id, task, arg: "" };
    let t = app.log_time();
    if app.log.append(t, &Event::Command(command)).is_ok() {
        let _ = app.tape.catch_up(app.log.bytes());
    }
}

/// Approves (`yes`) or refuses the oldest sealed suite awaiting the owner,
/// naming the digest the approval covers.
pub fn decide(app: &mut CityApp, yes: bool) {
    let Some((digest, suite)) =
        app.tape.head().hall.pending.iter().next().map(|(d, s)| (*d, s.clone()))
    else {
        return;
    };
    let t = app.log_time();
    let approval = SealedApproval { approved: yes, digest, suite: &suite };
    if app.log.append(t, &Event::SealedApproval(approval)).is_ok() {
        let _ = app.tape.catch_up(app.log.bytes());
    }
}
