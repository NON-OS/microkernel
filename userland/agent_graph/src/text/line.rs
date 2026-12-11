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

//! One line of a file, read into the draft or refused.

use alloc::vec::Vec;

use super::draft::{At, Draft, Pair};
use super::words;
use crate::graph::{Role, Seal, Unit};
use crate::limits::{MAX_SEALS, MAX_TASKS, MAX_WRITES};

pub fn take(d: &mut Draft, line: usize, raw: &[u8]) -> Result<(), &'static str> {
    if !raw.iter().all(|b| *b == b' ' || b.is_ascii_graphic()) {
        return Err("a graph file is printable ASCII, spaces and newlines");
    }
    if raw.is_empty() {
        return Ok(());
    }
    let parts: Vec<&[u8]> = raw.split(|b| *b == b' ').collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err("words are separated by single spaces");
    }
    if parts[0].starts_with(b"#") {
        return Ok(());
    }
    if !d.header {
        return header(d, &parts);
    }
    match (parts[0], &parts[1..]) {
        (b"nonos-taskgraph", _) => Err("the header is given once"),
        (b"project", [name]) => once(&mut d.project, line, words::project(name)?.to_vec()),
        (b"prompt", [hash]) => once(&mut d.prompt, line, words::hash(hash)?),
        (b"seal", [path, hash]) => seal(d, line, words::path(path)?, words::hash(hash)?),
        (b"role", [role, model]) => {
            let r = Role::from_word(role).ok_or("a role is planner, coder, tester or reviewer")?;
            once(&mut d.roles[r as usize], line, words::model(model)?.to_vec())
        }
        (b"budget", [unit, n]) => {
            let u = Unit::from_word(unit).ok_or("a unit is nox, tokens, wall or attempts")?;
            once(&mut d.budget[u as usize], line, words::number(n)?)
        }
        (b"task", [_, _, ..]) => task(d, line, raw),
        (b"after", [id, dep]) => pair(&mut d.after, line, words::id(id)?, words::id(dep)?),
        (b"writes", [id, folder]) => writes(d, line, words::id(id)?, words::path(folder)?),
        (b"proves", [id, path]) => pair(&mut d.proves, line, words::id(id)?, words::path(path)?),
        (b"limit", [id, unit, n]) => limit(d, line, words::id(id)?, unit, words::number(n)?),
        (
            b"project" | b"prompt" | b"seal" | b"role" | b"budget" | b"task" | b"after" | b"writes"
            | b"proves" | b"limit",
            _,
        ) => Err("the line has the wrong number of words"),
        _ => Err("the line is not one a graph file has"),
    }
}

fn header(d: &mut Draft, parts: &[&[u8]]) -> Result<(), &'static str> {
    match parts {
        [b"nonos-taskgraph", b"1"] => {
            d.header = true;
            Ok(())
        }
        [b"nonos-taskgraph", ..] => Err("this reader knows nonos-taskgraph 1 only"),
        _ => Err("the first line is nonos-taskgraph 1"),
    }
}

fn once<T>(slot: &mut Option<At<T>>, line: usize, v: T) -> Result<(), &'static str> {
    match slot {
        Some(_) => Err("the line is given once"),
        None => {
            *slot = Some(At { line, v });
            Ok(())
        }
    }
}

fn seal(d: &mut Draft, line: usize, path: &[u8], hash: [u8; 32]) -> Result<(), &'static str> {
    if d.seals.iter().any(|s| s.v.path == path) {
        return Err("a sealed test is named once");
    }
    if d.seals.len() == MAX_SEALS {
        return Err("a graph has at most 256 sealed tests");
    }
    d.seals.push(At { line, v: Seal { path: path.to_vec(), hash } });
    Ok(())
}

fn task(d: &mut Draft, line: usize, raw: &[u8]) -> Result<(), &'static str> {
    let mut split = raw.splitn(3, |b| *b == b' ').skip(1);
    let id = words::id(split.next().unwrap_or_default())?;
    let title = words::title(split.next().unwrap_or_default())?;
    if d.task_line(id).is_some() {
        return Err("a task id is given once");
    }
    if d.tasks.len() == MAX_TASKS {
        return Err("a graph has at most 512 tasks");
    }
    d.tasks.push(At { line, v: (id.to_vec(), title.to_vec()) });
    Ok(())
}

fn pair(list: &mut Vec<Pair>, line: usize, a: &[u8], b: &[u8]) -> Result<(), &'static str> {
    if list.iter().any(|p| p.v.0 == a && p.v.1 == b) {
        return Err("the line is given once");
    }
    list.push(At { line, v: (a.to_vec(), b.to_vec()) });
    Ok(())
}

fn writes(d: &mut Draft, line: usize, id: &[u8], folder: &[u8]) -> Result<(), &'static str> {
    if d.writes.iter().filter(|w| w.v.0 == id).count() == MAX_WRITES {
        return Err("a task writes at most 8 folders");
    }
    pair(&mut d.writes, line, id, folder)
}

fn limit(d: &mut Draft, line: usize, id: &[u8], unit: &[u8], n: u64) -> Result<(), &'static str> {
    let u = Unit::from_word(unit).ok_or("a unit is nox, tokens, wall or attempts")?;
    if d.limits.iter().any(|l| l.v.0 == id && l.v.1 == u) {
        return Err("a task has one limit in each unit");
    }
    d.limits.push(At { line, v: (id.to_vec(), u, n) });
    Ok(())
}
