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

//! A benchmark folder: one project per `<NN>-<name>/` folder, each with its
//! prompt, its grade (the tier, 1 to 5) and its sealed tests.

use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::read_project;

pub struct BenchProject {
    pub name: String,
    pub tier: u8,
    pub dir: PathBuf,
    pub prompt: String,
    pub seals: Vec<(String, String)>,
}

/// Every project of the benchmark, in name order.
pub fn projects(bench: &Path) -> Result<Vec<BenchProject>, String> {
    let listed = fs::read_dir(bench).map_err(|e| format!("{}: {e}", bench.display()))?;
    let entries = listed
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<Vec<PathBuf>, _>>()
        .map_err(|e| format!("{}: {e}", bench.display()))?;
    let mut dirs: Vec<PathBuf> =
        entries.into_iter().filter(|p| p.join("GRADE").is_file()).collect();
    dirs.sort();
    dirs.into_iter()
        .map(|dir| {
            let name =
                dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let grade =
                fs::read_to_string(dir.join("GRADE")).map_err(|e| format!("{name}/GRADE: {e}"))?;
            let tier = grade
                .trim()
                .parse()
                .ok()
                .filter(|t| (1..=5).contains(t))
                .ok_or(format!("{name}/GRADE is a tier, 1 to 5"))?;
            let (prompt, seals) = read_project(&dir)?;
            Ok(BenchProject { name, tier, dir, prompt, seals })
        })
        .collect()
}
