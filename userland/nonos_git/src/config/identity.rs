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
//! Who a commit is made under: `user.name` and `user.email`, from the
//! repository's config over the global one, as git reads them.

extern crate alloc;

use alloc::format;
use alloc::string::String;

use crate::storage::Storage;

use super::strict::{get, ConfigError};

/// A name and email ready to stand in a commit's author and committer lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub email: String,
}

/// Why there is no identity to commit under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentityError {
    /// Neither file sets `user.name` (`name`) or `user.email` (`email`).
    /// Git would guess them from the host; this refuses instead, as git
    /// does with `user.useConfigOnly`.
    Unset { name: bool, email: bool },
    /// A name made only of characters git's cleaning drops ("name consists
    /// only of disallowed characters").
    EmptyName,
    /// A config file git itself would refuse: which file, and the line.
    Config { path: String, line: usize },
}

/// The identity `git_dir`'s config gives, with the global config (the
/// user's `~/.gitconfig`, as a storage and a path in it, which need not be
/// the repository's) under it. Each value is cleaned as git cleans it
/// (`clean`). A config file that does not exist is empty.
pub fn identity<S: Storage, G: Storage>(
    storage: &S,
    git_dir: &str,
    global: Option<(&G, &str)>,
) -> Result<Identity, IdentityError> {
    let local = format!("{git_dir}/config");
    let mut name = None;
    let mut email = None;
    let files = global
        .map(|(g, p)| (g.read(p), p))
        .into_iter()
        .chain([(storage.read(&local), local.as_str())]);
    for (read, path) in files {
        let Ok(raw) = read else { continue };
        let fail =
            |e: ConfigError| IdentityError::Config { path: String::from(path), line: e.line };
        let text = core::str::from_utf8(&raw).map_err(|_| fail(ConfigError { line: 1 }))?;
        // A key with no `=` is missing its value, which git refuses as
        // "bad config variable" at that line rather than treat as empty.
        for (key, slot) in [("name", &mut name), ("email", &mut email)] {
            if let Some(entry) = get(text, "user", key).map_err(fail)? {
                let line = entry.line;
                *slot = Some(entry.value.ok_or_else(|| fail(ConfigError { line }))?);
            }
        }
    }
    let (Some(name), Some(email)) = (name.as_deref(), email.as_deref()) else {
        return Err(IdentityError::Unset { name: name.is_none(), email: email.is_none() });
    };
    let name = clean(name);
    if name.is_empty() {
        return Err(IdentityError::EmptyName);
    }
    Ok(Identity { name, email: clean(email) })
}

/// `strbuf_addstr_without_crud`: drop `<`, `>` and newlines anywhere, since
/// they would end the name or email early in a commit header, then drop
/// "crud" from both ends: control bytes, space, and `,:;<>"\'` (git 2.43
/// no longer counts `.`, so "A." keeps its dot).
pub fn clean(s: &str) -> String {
    let crud = |c: char| (c as u32) <= 32 || ",:;<>\"\\'".contains(c);
    let kept: String = s.chars().filter(|&c| c != '<' && c != '>' && c != '\n').collect();
    String::from(kept.trim_matches(crud))
}
