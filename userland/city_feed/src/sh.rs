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
//! Running git, and fitting what it says into a text field.

use std::process::Command;

pub fn git(repo: &str, args: &[&str], input: Option<&str>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    let out = match input {
        None => cmd.output(),
        Some(text) => {
            use std::io::Write;
            let piped = std::process::Stdio::piped;
            cmd.stdin(piped()).stdout(piped()).stderr(piped());
            let mut child = cmd.spawn().map_err(|e| format!("git: {e}"))?;
            // Written from its own thread: git answers as it reads, and a
            // large question would otherwise fill both pipes and stall.
            let mut stdin = child.stdin.take().ok_or("git: no stdin")?;
            let text = text.to_string();
            let writer = std::thread::spawn(move || stdin.write_all(text.as_bytes()));
            let out = child.wait_with_output();
            writer
                .join()
                .map_err(|_| String::from("git: the stdin writer panicked"))?
                .map_err(|e| format!("git stdin: {e}"))?;
            out
        }
    }
    .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|_| String::from("git wrote something not UTF-8"))
}

/// The longest prefix of `s` that fits a text field.
pub fn fit(s: &str) -> &str {
    let mut end = s.len().min(nonos_eventlog::MAX_TEXT);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}
