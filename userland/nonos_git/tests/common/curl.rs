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
//! A transport over real HTTPS, through the `curl` binary, for the tests
//! that talk to a real forge. Those tests are `#[ignore]`d: they need the
//! network, and run only when asked for (`cargo test -- --ignored`).

use std::io::Write;
use std::process::{Command, Stdio};

use nonos_git::{Transport, TransportError};

pub struct Curl {
    /// The repository url, `https://host/owner/name.git`.
    pub base: String,
}

impl Curl {
    fn run(&self, path: &str, post: Option<(&str, &[u8])>) -> Result<Vec<u8>, TransportError> {
        let url = format!("{}{}", self.base, path);
        let mut cmd = Command::new("curl");
        cmd.args(["--silent", "--show-error", "--fail", "--location", "--max-time", "120"]);
        if let Some((ct, _)) = post {
            cmd.args(["--data-binary", "@-", "-H", &format!("Content-Type: {ct}")]);
        }
        cmd.arg(&url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|_| TransportError::Unreachable)?;
        let mut stdin = child.stdin.take().ok_or(TransportError::Closed)?;
        if let Some((_, body)) = post {
            stdin.write_all(body).map_err(|_| TransportError::Closed)?;
        }
        drop(stdin);
        let out = child.wait_with_output().map_err(|_| TransportError::Closed)?;
        if !out.status.success() {
            return Err(TransportError::Status(0));
        }
        Ok(out.stdout)
    }
}

impl Transport for Curl {
    fn get(&mut self, path: &str) -> Result<Vec<u8>, TransportError> {
        self.run(path, None)
    }

    fn post(
        &mut self,
        path: &str,
        content_type: &str,
        body: &[u8],
    ) -> Result<Vec<u8>, TransportError> {
        self.run(path, Some((content_type, body)))
    }
}
