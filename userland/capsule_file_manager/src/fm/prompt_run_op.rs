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

use super::disk::Disk;
use super::full_words::Refusals;
use super::selection_acting::acting;
use super::state::{PromptKind, State};

pub fn run_op(
    disk: &mut impl Disk,
    state: &State,
    kind: PromptKind,
    name: &str,
    target: &str,
) -> Result<&'static [u8], &'static str> {
    match kind {
        // Only where no file is: a name already taken keeps its file whole,
        // where an open that truncates would have emptied it.
        PromptKind::NewFile => match disk.write_new(target.as_bytes(), b"")? {
            true => Ok(b"created"),
            false => Err("already exists"),
        },
        PromptKind::MkDir => {
            disk.mkdir_one(target.as_bytes()).map(|_| b"folder created".as_slice())
        }
        PromptKind::Rename => {
            let old = state.entries.get(state.cursor).ok_or("no selection")?;
            disk.rename(old.full_path.trim_end_matches('/').as_bytes(), target.as_bytes())
                .map(|_| b"renamed".as_slice())
        }
        PromptKind::Tag => Err("tagging is not a filesystem op"),
        PromptKind::Delete => {
            if name != "y" {
                return Ok(b"not deleted");
            }
            // Delete what is selected, not just the row under the cursor:
            // copy, cut, duplicate and chmod all act on the selection, and the
            // help text promises "selection or cursor". Directories go through
            // rmdir, which was refused outright before.
            let targets = acting(state);
            if targets.is_empty() {
                return Err("no selection");
            }
            let mut met = Refusals::default();
            for (path, is_dir) in &targets {
                met.note(if *is_dir {
                    disk.rmdir(path.trim_end_matches('/').as_bytes(), true)
                } else {
                    disk.unlink(path.as_bytes())
                });
            }
            // The store keeps no trash, so the undo stack is emptied
            // (`undo_record.rs`) and the status says so.
            if met.none_done() {
                return Err(met.why("delete failed"));
            }
            Ok(met.words(
                b"deleted; a delete cannot be undone",
                b"some items not deleted; a delete cannot be undone",
                b"",
            ))
        }
    }
}
