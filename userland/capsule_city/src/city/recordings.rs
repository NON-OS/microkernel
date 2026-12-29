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
//! Recordings: the logs kept under /home/.city, listed newest last, and one
//! opened for replay with every log it was forked from, each fork checked
//! against its parent before it is laid on it.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_city::recorder::{follow, follow_due, fork_tape, Playhead, Tape};
use nonos_city::City;
use nonos_eventlog::{Event, LogError, LogReader};
use nonos_libc::mk_getpid;

use super::store::{path_of, DIR};

/// The largest log read back, and the deepest chain of forks followed.
pub const MAX_LOG: u32 = 64 * 1024 * 1024;
pub const MAX_DEPTH: usize = 16;

/// A recording opened for replay: its logs root first, and the tape of the
/// last.
pub struct Replay {
    pub logs: Vec<Vec<u8>>,
    pub tape: Tape,
    pub name: String,
}

/// The recordings kept, by file name.
pub fn list() -> Result<Vec<String>, &'static str> {
    let mut prefix = Vec::from(DIR);
    prefix.push(b'/');
    let mut names: Vec<String> = vfs::list_paths(mk_getpid(), &prefix)?
        .into_iter()
        .filter(|p| p.ends_with(".nevl"))
        .map(|p| String::from(p.rsplit('/').next().unwrap_or(&p)))
        .collect();
    names.sort();
    Ok(names)
}

/// The parent a log names in its first record, if it is a fork.
fn parent_of(log: &[u8]) -> Result<Option<[u8; 16]>, &'static str> {
    let first = LogReader::new(log).map_err(LogError::says)?.next();
    let Some(first) = first else { return Ok(None) };
    match first.map_err(LogError::says)?.event().map_err(LogError::says)? {
        Event::Fork(f) => Ok(Some(f.parent)),
        _ => Ok(None),
    }
}

/// Opens `name` and every log it was forked from.
pub fn open(name: &str) -> Result<Replay, &'static str> {
    let pid = mk_getpid();
    let mut path = Vec::from(DIR);
    path.push(b'/');
    path.extend_from_slice(name.as_bytes());
    let mut logs = alloc::vec![vfs::read_file(pid, &path, MAX_LOG)?];
    while let Some(parent) = parent_of(&logs[logs.len() - 1])? {
        if logs.len() > MAX_DEPTH {
            return Err("forks nested too deep");
        }
        logs.push(vfs::read_file(pid, &path_of(&parent), MAX_LOG)?);
    }
    logs.reverse();
    from_logs(logs, name)
}

/// A recording made of `logs`, root first, named `name`.
pub fn from_logs(logs: Vec<Vec<u8>>, name: &str) -> Result<Replay, &'static str> {
    // A file is not trusted as the log of the city is: each is read whole,
    // its chain and seals checked, before a tape folds it unchecked.
    for log in &logs {
        let whole = LogReader::new(log).map(|mut r| r.all(|x| x.is_ok()));
        if whole != Ok(true) {
            return Err("a recording that does not read");
        }
    }
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(&logs[0]).map_err(LogError::says)?;
    for pair in logs.windows(2) {
        tape = fork_tape(&tape, &pair[0], &pair[1]).map_err(|_| "a fork its parent refuses")?;
    }
    Ok(Replay { logs, tape, name: String::from(name) })
}

/// A recording at the live end of its slider follows its file: read again
/// every two seconds, the records it gained are drawn (nonos_city
/// recorder::follow). An agent run keeps its log whole in /home/.city after
/// each step (userland/tool_agent), so the City draws the run as it goes.
pub fn follow_tick(app: &mut super::app::CityApp) {
    let Some((replay, timeline)) = app.replay.as_mut() else { return };
    if !follow_due(timeline.playhead == Playhead::Live, app.now, app.followed_at) {
        return;
    }
    app.followed_at = app.now;
    let mut path = Vec::from(DIR);
    path.push(b'/');
    path.extend_from_slice(replay.name.as_bytes());
    let Ok(grown) = vfs::read_file(mk_getpid(), &path, MAX_LOG) else { return };
    let Some(log) = replay.logs.last_mut() else { return };
    let _ = follow(&mut replay.tape, log, grown);
}
