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

//! `docs/ship-manifest.toml`: one `[[section]]` table per directory under
//! `docs/`. The reader takes the keys the manifest uses (`dir`, `title`,
//! `ship`, `reason`, `skip`, `skip_reason`): a string, a boolean, or a
//! one-line array of strings. Any other line is an error, so a typo does not
//! pass as a missing key.

/// One section of the manifest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Section {
    pub dir: String,
    pub title: String,
    pub ship: bool,
    pub reason: String,
    /// Subdirectories of `dir` left out of the pack.
    pub skip: Vec<String>,
}

/// Read a manifest. The error names the line.
pub fn read(src: &str) -> Result<Vec<Section>, String> {
    let mut out: Vec<Section> = Vec::new();
    for (n, raw) in src.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[section]]" {
            out.push(Section::default());
            continue;
        }
        let bad = || format!("ship-manifest.toml:{}: cannot read `{line}`", n + 1);
        let (key, value) = line.split_once('=').ok_or_else(bad)?;
        let s = out.last_mut().ok_or_else(bad)?;
        let value = value.trim();
        match key.trim() {
            "dir" => s.dir = string(value).ok_or_else(bad)?,
            "title" => s.title = string(value).ok_or_else(bad)?,
            "reason" => s.reason = string(value).ok_or_else(bad)?,
            "skip_reason" => {
                string(value).ok_or_else(bad)?;
            }
            "ship" => {
                s.ship = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(bad()),
                }
            }
            "skip" => {
                let inner =
                    value.strip_prefix('[').and_then(|v| v.strip_suffix(']')).ok_or_else(bad)?;
                for item in inner.split(',').map(str::trim).filter(|i| !i.is_empty()) {
                    s.skip.push(string(item).ok_or_else(bad)?);
                }
            }
            _ => return Err(bad()),
        }
    }
    for s in &out {
        if s.dir.is_empty() || s.title.is_empty() || s.reason.is_empty() {
            return Err(format!(
                "ship-manifest.toml: section `{}` needs dir, title and reason",
                s.dir
            ));
        }
    }
    Ok(out)
}

fn string(v: &str) -> Option<String> {
    let inner = v.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains('"')).then(|| inner.to_string())
}
