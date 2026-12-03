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
//! The archiver and ranlib the kernel's C and assembly archives are made
//! with: LLVM's, from the environment, PATH or a Homebrew prefix.

use std::env;
use std::path::PathBuf;

pub(crate) fn configure_cross_archive(build: &mut cc::Build) {
    if let Some(path) = find_build_tool("LLVM_AR", "llvm-ar") {
        build.archiver(path);
    }
    if let Some(path) = find_build_tool("LLVM_RANLIB", "llvm-ranlib") {
        build.ranlib(path);
    }
}

fn find_build_tool(env_key: &str, tool: &str) -> Option<PathBuf> {
    if let Some(path) = env::var_os(env_key).map(PathBuf::from).filter(|p| p.exists()) {
        return Some(path);
    }
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let path = dir.join(tool);
            if path.exists() {
                return Some(path);
            }
        }
    }
    for dir in ["/usr/local/opt/llvm/bin", "/opt/homebrew/opt/llvm/bin"] {
        let path = PathBuf::from(dir).join(tool);
        if path.exists() {
            return Some(path);
        }
    }
    None
}
