// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The mode of a carried file. The pack holds names and bytes alone, and
//! fs::write gives a new file no execute bit, so the programs carry.sh lays
//! out (cargo under rust/bin/, rust-lld under rust/lib/rustlib/TRIPLE/bin/)
//! get 0755 here, as their dist tarballs give them.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Whether the carried name is a program cargo or rustc starts.
pub fn program(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    matches!(parts.as_slice(), ["rust", "bin", _] | ["rust", "lib", "rustlib", _, "bin", _])
}

/// Give the program at `path` the execute bits; any other file is left as
/// written. An error names the path and what the call returned.
pub fn set(path: &Path, name: &str) -> Result<(), String> {
    if !program(name) {
        return Ok(());
    }
    let have = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if have.permissions().mode() & 0o777 == 0o755 {
        return Ok(());
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_carried_programs_are_the_programs() {
        assert!(program("rust/bin/cargo"));
        assert!(program("rust/lib/rustlib/x86_64-unknown-linux-musl/bin/rust-lld"));
        for name in [
            "rust/lib/rustlib/x86_64-nonos-user/target.json",
            "rust/lib/rustlib/a/lib/b.rlib",
            "work/rg/Cargo.lock",
            "work/hello.rs",
            "rust/bin/sub/a",
            "bin/cargo",
        ] {
            assert!(!program(name), "{name}");
        }
    }

    #[test]
    fn a_program_gets_the_execute_bits_and_a_file_keeps_its_mode() {
        let dir = std::env::temp_dir().join(format!("nonos-rustc-mode-{}", std::process::id()));
        let (prog, file) = (dir.join("cargo"), dir.join("hello.rs"));
        assert!(fs::create_dir_all(&dir).is_ok());
        for p in [&prog, &file] {
            assert!(fs::write(p, b"x").is_ok());
            assert!(fs::set_permissions(p, fs::Permissions::from_mode(0o644)).is_ok());
        }
        assert_eq!(set(&prog, "rust/bin/cargo"), Ok(()));
        assert_eq!(set(&file, "work/hello.rs"), Ok(()));
        let mode = |p: &Path| fs::metadata(p).map(|m| m.permissions().mode() & 0o777).ok();
        assert_eq!((mode(&prog), mode(&file)), (Some(0o755), Some(0o644)));
        assert!(set(&dir.join("gone"), "rust/bin/gone").is_err());
        assert!(fs::remove_dir_all(&dir).is_ok());
    }
}
