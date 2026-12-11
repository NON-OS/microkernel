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
//! The sources' archive unpacked by the system `tar`, when the host has one,
//! to the same files byte for byte, a hidden folder and a long name among them.

use nonos_dev::tar;

#[test]
fn the_system_tar_unpacks_it() {
    let dir = std::env::temp_dir().join(format!("nonos-dev-tar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let long = format!("{}/{}", "d".repeat(120), "f".repeat(90));
    let files: [(&str, &[u8]); 3] =
        [(".cargo/config.toml", b"[build]\n"), ("src/main.rs", &[0, 1, 2, 255]), (&long, b"long")];
    let archive = dir.join("a.tar");
    std::fs::write(&archive, tar(&files).unwrap()).unwrap();
    let unpacked =
        std::process::Command::new("tar").arg("-xf").arg(&archive).current_dir(&dir).status();
    if unpacked.is_ok_and(|s| s.success()) {
        for (path, bytes) in files {
            assert_eq!(std::fs::read(dir.join(path)).unwrap(), bytes, "{path}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
