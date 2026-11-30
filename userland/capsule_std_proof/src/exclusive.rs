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

//! OpenOptions::create_new as a lock: two threads race to create the same
//! file, round after round, and exactly one of them may get it each time.
//! The other must see AlreadyExists, and the winner's bytes must be intact.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::sync::{Arc, Barrier};
use std::thread;

const PATH: &str = "/tmp/std_proof.lock";
const ROUNDS: u32 = 50;

pub fn prove() -> Result<String, String> {
    let _ = fs::remove_file(PATH);
    for round in 0..ROUNDS {
        let start = Arc::new(Barrier::new(2));
        let racers: Vec<_> = (0..2u8)
            .map(|id| {
                let start = Arc::clone(&start);
                thread::spawn(move || {
                    start.wait();
                    match OpenOptions::new().write(true).create_new(true).open(PATH) {
                        Ok(mut f) => f.write_all(&[id]).map(|()| true).map_err(|e| e.to_string()),
                        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
                        Err(e) => Err(e.to_string()),
                    }
                })
            })
            .collect();
        let mut won = Vec::new();
        for (id, racer) in racers.into_iter().enumerate() {
            match racer.join() {
                Ok(Ok(true)) => won.push(id as u8),
                Ok(Ok(false)) => {}
                Ok(Err(e)) => return Err(format!("round {round}: {e}")),
                Err(_) => return Err(format!("round {round}: a racer panicked")),
            }
        }
        if won.len() != 1 {
            return Err(format!("round {round}: {} threads created the file", won.len()));
        }
        let held = fs::read(PATH).map_err(|e| format!("round {round}: read: {e}"))?;
        if held != won {
            return Err(format!(
                "round {round}: the file holds {held:?}, its creator wrote {won:?}"
            ));
        }
        fs::remove_file(PATH).map_err(|e| format!("round {round}: remove: {e}"))?;
    }
    Ok(format!("{ROUNDS} rounds of two threads racing create_new, one winner each"))
}
