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

//! The llama.cpp server behind the engine: started on the file of a model when
//! that model is asked for, stopped when another is, and waited on until it
//! says it is ready.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::abi::EngineError;
use super::http::request;
use super::llama::Llama;

/// How long a model may take to load.
const START: Duration = Duration::from_secs(300);

impl Llama {
    /// Makes sure the server is up with `model` loaded.
    pub(super) fn serve(&mut self, model: &str) -> Result<(), EngineError> {
        if self.running.as_ref().is_some_and(|(m, _)| m == model) {
            return Ok(());
        }
        self.stop();
        // Something else answering here would be taken for the model asked for.
        if request(self.port, "GET", "/health", b"", Duration::from_secs(2)).is_ok() {
            return Err(EngineError::Failed(format!(
                "port {} is already served by another process",
                self.port
            )));
        }
        let file = self
            .models
            .iter()
            .find(|m| m.name == model)
            .ok_or(EngineError::UnknownModel(model.into()))?;
        let mut command = Command::new(&self.server);
        command.arg("-m").arg(&file.path);
        if let Some(lora) = &file.lora {
            command.arg("--lora").arg(lora);
        }
        let child = command
            .args(["--host", "127.0.0.1", "--port", &self.port.to_string()])
            .args(["-t", &self.threads.to_string(), "-c", &self.context.to_string(), "-np", "1"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                EngineError::Failed(format!("cannot start {}: {e}", self.server.display()))
            })?;
        self.running = Some((model.into(), child));
        let since = Instant::now();
        while since.elapsed() < START {
            if let Some((_, child)) = self.running.as_mut() {
                if let Ok(Some(status)) = child.try_wait() {
                    self.running = None;
                    return Err(EngineError::Failed(format!(
                        "the server for {model} ended while loading: {status}"
                    )));
                }
            }
            if let Ok((200, _)) = request(self.port, "GET", "/health", b"", Duration::from_secs(5))
            {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        self.stop();
        Err(EngineError::Failed(format!("{model} did not load within {}s", START.as_secs())))
    }

    pub(super) fn stop(&mut self) {
        if let Some((_, mut child)) = self.running.take() {
            // A server that already ended is only reaped; one still running
            // is killed first. Neither failure has a caller to go to: it is
            // logged, since a server left running holds its port and memory.
            if !matches!(child.try_wait(), Ok(Some(_))) {
                if let Err(e) = child.kill() {
                    eprintln!("forge: the model server would not stop: {e}");
                }
            }
            if let Err(e) = child.wait() {
                eprintln!("forge: the model server was not reaped: {e}");
            }
        }
    }
}
