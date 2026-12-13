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

use alloc::vec::Vec;
use nonos_app_skeleton::clients::vfs::list_paths;
use nonos_app_skeleton::EventOutcome;

use super::complete::{command_candidates, common_prefix};
use super::word_candidates::word_candidates;
use crate::term::cwd::resolve;
use crate::term::state::State;

// Tab completion. The first token completes against command names; any
// later token completes against VFS paths. The completion extends the
// word by the candidates' common prefix; if nothing can be extended and
// several candidates exist, they are listed beside the prompt.
pub fn on_tab(state: &mut State) -> EventOutcome {
    let line = state.line.as_bytes().to_vec();
    let start = line.iter().rposition(|&b| b == b' ').map(|i| i + 1).unwrap_or(0);
    let word = &line[start..];
    // The first word is a command; a later word is usually a path, except
    // after the handful of commands whose argument is itself a command name.
    let first = line.split(|&b| b == b' ').next().unwrap_or(b"");
    let complete_command = start == 0 || super::complete::takes_command_argument(first);
    let (cands, base): (Vec<Vec<u8>>, Vec<u8>) =
        if let Some(words) = word_candidates(&line[..start], word) {
            (words.iter().map(|c| c.to_vec()).collect(), word.to_vec())
        } else if complete_command {
            (command_candidates(word).iter().map(|c| c.to_vec()).collect(), word.to_vec())
        } else {
            // A listing names a directory: the one that holds the word is
            // listed, and its names kept by what the word begins with.
            let resolved = resolve(state.cwd.as_bytes(), word);
            let cut = resolved.iter().rposition(|&b| b == b'/').filter(|&i| i > 0);
            let dir = cut.map_or(&b"/"[..], |i| &resolved[..i]);
            match list_paths(state.owner_pid, dir) {
                Ok(paths) => {
                    let names = paths.iter().map(|s| s.as_bytes().to_vec());
                    (names.filter(|n| n.starts_with(&resolved)).collect(), resolved)
                }
                Err(_) => return EventOutcome::Repaint,
            }
        };
    if cands.is_empty() {
        return EventOutcome::Repaint;
    }
    let refs: Vec<&[u8]> = cands.iter().map(|c| c.as_slice()).collect();
    let cp = common_prefix(&refs);
    let extension = cp.get(base.len()..).unwrap_or(b"");
    if !extension.is_empty() {
        let mut nl = line[..start].to_vec();
        nl.extend_from_slice(word);
        nl.extend_from_slice(extension);
        state.line.replace(&nl);
    } else if cands.len() > 1 {
        // Shown beside the prompt until the next key, never written into the
        // scrollback, where they used to land in the last command's output.
        state.completions = cands;
    }
    EventOutcome::Repaint
}
