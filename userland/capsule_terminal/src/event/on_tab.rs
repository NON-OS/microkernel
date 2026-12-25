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
use super::complete_path::{children, extension, offer, split};
use super::word_candidates::word_candidates;
use crate::term::cwd::resolve;
use crate::term::state::State;

// Tab completion. The first token completes against command names; any
// later token completes against the names in the folder it points into.
// The completion extends the word by the candidates' common prefix (a single
// file whole, with a space after it); if nothing can be extended and several
// candidates exist, they are listed beside the prompt.
pub fn on_tab(state: &mut State) -> EventOutcome {
    let line = state.line.as_bytes().to_vec();
    let start = line.iter().rposition(|&b| b == b' ').map(|i| i + 1).unwrap_or(0);
    let word = &line[start..];
    // The first word is a command; a later word is usually a path, except
    // after the handful of commands whose argument is itself a command name.
    let first = line.split(|&b| b == b' ').next().unwrap_or(b"");
    let complete_command = start == 0 || super::complete::takes_command_argument(first);
    let (cands, shown, ext): (Vec<Vec<u8>>, Vec<Vec<u8>>, Vec<u8>) =
        if let Some(words) = word_candidates(&line[..start], word) {
            let cands: Vec<Vec<u8>> = words.iter().map(|c| c.to_vec()).collect();
            let ext = prefix_past(word, &cands);
            (cands.clone(), cands, ext)
        } else if complete_command {
            let cands: Vec<Vec<u8>> = command_candidates(word).iter().map(|c| c.to_vec()).collect();
            let ext = prefix_past(word, &cands);
            (cands.clone(), cands, ext)
        } else {
            // The folder the word points into is listed, and its own names
            // kept by what the word's last part begins with.
            let (head, _) = split(word);
            let dir = resolve(state.cwd.as_bytes(), head);
            match list_paths(state.owner_pid, &dir) {
                Ok(paths) => {
                    let o = offer(word, &children(&dir, &paths));
                    let ext = extension(word, &o.words);
                    (o.words, o.shown, ext)
                }
                Err(_) => return EventOutcome::Repaint,
            }
        };
    if cands.is_empty() {
        return EventOutcome::Repaint;
    }
    if !ext.is_empty() {
        let mut nl = line[..start].to_vec();
        nl.extend_from_slice(word);
        nl.extend_from_slice(&ext);
        state.line.replace(&nl);
    } else if cands.len() > 1 {
        // Shown beside the prompt until the next key, never written into the
        // scrollback, where they used to land in the last command's output.
        state.completions = shown;
    }
    EventOutcome::Repaint
}

/// What every one of `cands` begins with past `word`.
fn prefix_past(word: &[u8], cands: &[Vec<u8>]) -> Vec<u8> {
    let refs: Vec<&[u8]> = cands.iter().map(|c| c.as_slice()).collect();
    common_prefix(&refs).get(word.len()..).unwrap_or(b"").to_vec()
}
