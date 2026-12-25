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

//! List a directory. Shows the immediate children of each target (the working
//! directory by default), directories suffixed with a slash, one per line; a
//! file operand is listed as itself, ahead of the directories.
//! Flags take the usual short-option shape: `-l -a -h -1 -R -t -S`, clustered
//! or separate, with `--` ending the flag run.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_shell::edit::shown::shown_first;

use super::ls_emit::emit;
use super::ls_flags::{parse, LsFlags};
use super::ls_list::{children, visible};
use super::ls_long::Row;
use super::ls_missing::missing_line;
use super::ls_order::file_lines;
use super::{abspath, pid};
use crate::command::output::Output;
use crate::term::state::State;

pub fn ls(state: &mut State, argv: &[&[u8]]) {
    let (flags, operands) = match parse(argv) {
        Ok(parsed) => parsed,
        Err(rest) => {
            let mut msg = Vec::from(&b"ls: unrecognized option -- "[..]);
            msg.extend_from_slice(&shown_first(rest));
            Output::new(&mut state.scrollback).writeln(&msg);
            return;
        }
    };
    let mut queue: Vec<Vec<u8>> = Vec::new();
    let mut files: Vec<Row> = Vec::new();
    if operands.is_empty() {
        queue.push(dirpath(state, b"."));
    }
    for operand in &operands {
        match file_row(state, operand) {
            Some(row) => files.push(row),
            None => queue.push(dirpath(state, operand)),
        }
    }
    let header = flags.recurse || operands.len() > 1;
    let lead = !files.is_empty();
    let mut out = Output::new(&mut state.scrollback);
    file_lines(files, &flags).iter().for_each(|line| out.writeln(line));
    walk(state, queue, &flags, header, lead);
}

/// The row for an operand vfs names a file, listed as Linux ls lists it;
/// None for a directory, or a path the stat could not answer, which the
/// walk then lists or says is not there.
fn file_row(state: &mut State, operand: &[u8]) -> Option<Row> {
    let path = abspath(state, operand);
    match vfs::stat_full(pid(state), &path) {
        Ok((size, false, mtime, writable)) => {
            Some(Row { name: operand.to_vec(), size, is_dir: false, mtime, writable })
        }
        Ok(_) | Err(_) => None,
    }
}

fn dirpath(state: &State, arg: &[u8]) -> Vec<u8> {
    let mut dir = abspath(state, arg);
    if dir.last() != Some(&b'/') {
        dir.push(b'/');
    }
    dir
}

/// List each queued directory; `lead` says file lines came first, so the
/// first header is parted from them by a blank line, as the rest are.
fn walk(state: &mut State, mut queue: Vec<Vec<u8>>, flags: &LsFlags, header: bool, lead: bool) {
    let mut i = 0;
    while i < queue.len() {
        let dir = queue[i].clone();
        i += 1;
        if header && (i > 1 || lead) {
            Output::new(&mut state.scrollback).writeln(b"");
        }
        let Some(found) = children(state, &dir) else { continue };
        if found.is_empty() && missing(state, &dir) {
            continue;
        }
        let names = visible(found, flags.all);
        let subs = emit(state, &dir, names, flags, header);
        if flags.recurse {
            queue.extend(subs);
        }
    }
}

/// Whether `dir`, which listed nothing, is not there: said, with the exit
/// status 2 of an operand ls cannot access.
fn missing(state: &mut State, dir: &[u8]) -> bool {
    let owner = pid(state);
    let path = dir.strip_suffix(b"/").filter(|p| !p.is_empty()).unwrap_or(dir);
    let Some(line) = missing_line(dir, vfs::lookup(owner, path), vfs::errmsg) else { return false };
    Output::new(&mut state.scrollback).writeln(&line);
    state.last_status = 2;
    true
}
