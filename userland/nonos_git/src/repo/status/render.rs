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

//! A `Status` as `git status -uno` (git 2.43, hints on) prints it, line
//! for line.

extern crate alloc;

use alloc::format;
use alloc::string::String;

use super::{Change, Conflict, Status, StatusHead};

fn abbrev(id: &crate::oid::ObjectId) -> String {
    String::from(&id.to_hex()[..7])
}

fn plural(n: usize, one: &str, many: &str) -> String {
    match n {
        1 => format!("{n} {one}"),
        _ => format!("{n} {many}"),
    }
}

/// git's labels are padded to the longest of their kind, plus one.
fn change(c: Change) -> &'static str {
    match c {
        Change::Added => "new file:   ",
        Change::Modified => "modified:   ",
        Change::Deleted => "deleted:    ",
    }
}

fn conflict(c: Conflict) -> &'static str {
    match c {
        Conflict::BothDeleted => "both deleted:    ",
        Conflict::AddedByUs => "added by us:     ",
        Conflict::DeletedByThem => "deleted by them: ",
        Conflict::AddedByThem => "added by them:   ",
        Conflict::DeletedByUs => "deleted by us:   ",
        Conflict::BothAdded => "both added:      ",
        Conflict::BothModified => "both modified:   ",
    }
}

/// git quotes a path with a byte outside printable ASCII, a quote or a
/// backslash, escaping as C does and the rest in octal (core.quotePath).
fn path(p: &str) -> String {
    let plain = p.bytes().all(|b| (0x20..0x7f).contains(&b) && b != b'"' && b != b'\\');
    if plain {
        return String::from(p);
    }
    let mut out = String::from("\"");
    for b in p.bytes() {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\t' => out.push_str("\\t"),
            b'\n' => out.push_str("\\n"),
            0x07 => out.push_str("\\a"),
            0x08 => out.push_str("\\b"),
            0x0b => out.push_str("\\v"),
            0x0c => out.push_str("\\f"),
            b'\r' => out.push_str("\\r"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\{b:03o}")),
        }
    }
    out.push('"');
    out
}

pub fn render_status(s: &Status) -> String {
    let mut out = String::new();
    let mut line = |text: &str| {
        out.push_str(text);
        out.push('\n');
    };
    match (&s.head, &s.rebase) {
        (StatusHead::Detached(_), Some(r)) => line(&format!(
            "{}rebase in progress; onto {}",
            if r.interactive { "interactive " } else { "" },
            abbrev(&r.onto)
        )),
        (StatusHead::Branch(b), _) => line(&format!("On branch {b}")),
        (StatusHead::Detached(id), None) => line(&format!("HEAD detached at {}", abbrev(id))),
    }
    if let Some(t) = &s.tracking {
        match t.counts {
            None => {
                line(&format!("Your branch is based on '{}', but the upstream is gone.", t.name));
                line("  (use \"git branch --unset-upstream\" to fixup)");
            }
            Some((0, 0)) => line(&format!("Your branch is up to date with '{}'.", t.name)),
            Some((ahead, 0)) => {
                line(&format!(
                    "Your branch is ahead of '{}' by {}.",
                    t.name,
                    plural(ahead, "commit", "commits")
                ));
                line("  (use \"git push\" to publish your local commits)");
            }
            Some((0, behind)) => {
                line(&format!(
                    "Your branch is behind '{}' by {}, and can be fast-forwarded.",
                    t.name,
                    plural(behind, "commit", "commits")
                ));
                line("  (use \"git pull\" to update your local branch)");
            }
            Some((ahead, behind)) => {
                line(&format!("Your branch and '{}' have diverged,", t.name));
                line(&format!(
                    "and have {ahead} and {behind} different commits each, respectively."
                ));
                line("  (use \"git pull\" if you want to integrate the remote branch with yours)");
            }
        }
        line("");
    }
    if s.unborn {
        line("");
        line("No commits yet");
        line("");
    }
    let unmerged = !s.unmerged.is_empty();
    if s.merging {
        if unmerged {
            line("You have unmerged paths.");
            line("  (fix conflicts and run \"git commit\")");
            line("  (use \"git merge --abort\" to abort the merge)");
        } else {
            line("All conflicts fixed but you are still merging.");
            line("  (use \"git commit\" to conclude merge)");
        }
        line("");
    }
    if let Some(r) = &s.rebase {
        let pick = |(id, rest): &(crate::oid::ObjectId, String)| {
            format!("   pick {}{}{rest}", abbrev(id), if rest.is_empty() { "" } else { " " })
        };
        if r.interactive && !r.done.is_empty() {
            let n = r.done.len();
            line(&match n {
                1 => String::from("Last command done (1 command done):"),
                _ => format!("Last commands done ({n} commands done):"),
            });
            for d in &r.done[n.saturating_sub(2)..] {
                line(&pick(d));
            }
            if n > 2 {
                line("  (see more in file .git/rebase-merge/done)");
            }
        }
        if !r.interactive {
        } else if r.todo.is_empty() {
            line("No commands remaining.");
        } else {
            let n = r.todo.len();
            line(&match n {
                1 => String::from("Next command to do (1 remaining command):"),
                _ => format!("Next commands to do ({n} remaining commands):"),
            });
            for t in &r.todo[..n.min(2)] {
                line(&pick(t));
            }
            line("  (use \"git rebase --edit-todo\" to view and edit)");
        }
        line(&format!(
            "You are currently rebasing branch '{}' on '{}'.",
            r.branch,
            abbrev(&r.onto)
        ));
        if unmerged {
            line("  (fix conflicts and then run \"git rebase --continue\")");
            line("  (use \"git rebase --skip\" to skip this patch)");
            line("  (use \"git rebase --abort\" to check out the original branch)");
        } else {
            line("  (all conflicts fixed: run \"git rebase --continue\")");
        }
        line("");
    }
    // A merge in progress takes no unstage hint; a rebase does.
    let from_commit = !s.merging;
    if !s.staged.is_empty() {
        line("Changes to be committed:");
        if from_commit {
            line(if s.unborn {
                "  (use \"git rm --cached <file>...\" to unstage)"
            } else {
                "  (use \"git restore --staged <file>...\" to unstage)"
            });
        }
        for (p, c) in &s.staged {
            line(&format!("\t{}{}", change(*c), path(p)));
        }
        line("");
    }
    if unmerged {
        line("Unmerged paths:");
        if from_commit {
            line(if s.unborn {
                "  (use \"git rm --cached <file>...\" to unstage)"
            } else {
                "  (use \"git restore --staged <file>...\" to unstage)"
            });
        }
        let both_deleted = s.unmerged.iter().any(|(_, c)| *c == Conflict::BothDeleted);
        let del_mod = s
            .unmerged
            .iter()
            .any(|(_, c)| matches!(c, Conflict::DeletedByThem | Conflict::DeletedByUs));
        if !both_deleted {
            line(if del_mod {
                "  (use \"git add/rm <file>...\" as appropriate to mark resolution)"
            } else {
                "  (use \"git add <file>...\" to mark resolution)"
            });
        } else if !del_mod {
            line("  (use \"git rm <file>...\" to mark resolution)");
        } else {
            line("  (use \"git add/rm <file>...\" as appropriate to mark resolution)");
        }
        for (p, c) in &s.unmerged {
            line(&format!("\t{}{}", conflict(*c), path(p)));
        }
        line("");
    }
    if !s.unstaged.is_empty() {
        line("Changes not staged for commit:");
        let deleted = s.unstaged.iter().any(|(_, c)| *c == Change::Deleted);
        line(if deleted {
            "  (use \"git add/rm <file>...\" to update what will be committed)"
        } else {
            "  (use \"git add <file>...\" to update what will be committed)"
        });
        line("  (use \"git restore <file>...\" to discard changes in working directory)");
        for (p, c) in &s.unstaged {
            line(&format!("\t{}{}", change(*c), path(p)));
        }
        line("");
    }
    let committable = !s.staged.is_empty();
    let dirty = !s.unstaged.is_empty() || unmerged;
    if committable {
        line("Untracked files not listed (use -u option to show untracked files)");
    } else if dirty {
        line("no changes added to commit (use \"git add\" and/or \"git commit -a\")");
    } else if s.unborn {
        line("nothing to commit (create/copy files and use \"git add\" to track)");
    } else {
        line("nothing to commit (use -u to show untracked files)");
    }
    out
}
