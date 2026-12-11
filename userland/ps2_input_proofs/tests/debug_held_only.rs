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

//! driver.ps2_kbd0 holds no Debug capability, and every MkDebug it made was refused:
//! a call a boot made over and over for nothing. Each line it writes now goes
//! through libc debug_line_if_held, which asks once (MkCapCheck) and then
//! makes no call at all without Debug. No file of capsule_driver_ps2_input calls the bare
//! debug_line.

use std::path::Path;

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).expect("the capsule's source") {
        let p = e.expect("a directory entry").path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn no_line_goes_out_without_asking_for_debug_first() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_driver_ps2_input/src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    assert!(!files.is_empty());
    let mut bare = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).expect("a source file");
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains("bytes::debug_line")
                || code.contains(" debug_line(")
                || code.contains("(debug_line(")
            {
                bare.push(format!("{}:{}", f.display(), n + 1));
            }
        }
    }
    assert!(bare.is_empty(), "bare debug_line calls: {bare:?}");
}
