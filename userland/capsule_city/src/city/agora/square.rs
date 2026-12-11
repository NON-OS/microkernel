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
//! The Agora in the city: the line to net.nym, what the city keeps of its
//! peers, and what the owner is doing in the panel. Once a look it reads
//! what was delivered, answers, and writes what happened into the city
//! log; the sends of the owner go out as they are asked for.

use alloc::string::String;

use city_agora::nymwire::Joiner;
use city_agora::{Agora, Own, Send};
use nonos_eventlog::{LogError, LogWriter};

use super::line::Line;
use super::notes::write;
use super::view::Visited;

pub struct Square {
    line: Option<Line>,
    pub status: &'static str,
    pub agora: Agora,
    joiner: Joiner,
    pub panel: bool,
    pub picked: usize,
    /// A message being written to the picked peer.
    pub draft: Option<String>,
    pub visited: Visited,
}

impl Square {
    pub fn new() -> Square {
        Square {
            line: None,
            status: "Not yet on the mixnet",
            agora: Agora::new("city"),
            joiner: Joiner::new(),
            panel: false,
            picked: 0,
            draft: None,
            visited: Visited::new(),
        }
    }

    /// One look: on the line if not yet, then what was delivered, answered,
    /// and written down. `open` is the law of the owner on visitors.
    pub fn look(
        &mut self,
        log: &mut LogWriter,
        t: u64,
        records: u64,
        open: bool,
    ) -> Result<(), LogError> {
        self.agora.open = open;
        if self.line.is_none() {
            match Line::open().and_then(|mut l| l.address().map(|a| (l, a))) {
                Ok((line, me)) => {
                    crate::city::agora_lines::address(&me);
                    self.agora.me = Some(me);
                    self.line = Some(line);
                    self.status = "On the mixnet";
                }
                Err(why) => {
                    crate::city::agora_lines::off(why);
                    self.status = why;
                    return Ok(());
                }
            }
        }
        let Some(line) = self.line.as_mut() else { return Ok(()) };
        let batch = match line.receive() {
            Ok(batch) => batch,
            Err(why) => {
                crate::city::agora_lines::off(why);
                self.status = why;
                return Ok(());
            }
        };
        let log_id = nonos_eventlog::LogHeader::decode(log.bytes())?.log_id;
        let mut notes = alloc::vec::Vec::new();
        for message in self.joiner.take(&batch) {
            let own = Own { log_id, log: log.bytes(), records };
            let out = self.agora.on_message(&message, &own, t);
            notes.extend(out.notes);
            for send in out.sends {
                self.send(send);
            }
        }
        crate::city::agora_lines::peers(&self.agora.peers);
        for n in &notes {
            crate::city::agora_lines::noted(n);
            write(log, t, n)?;
        }
        Ok(())
    }

    /// Carries one frame out, saying in the panel if it could not go.
    pub fn send(&mut self, (to, frame): Send) {
        let Some(line) = self.line.as_mut() else { return };
        match frame.encode() {
            Ok(bytes) => {
                if let Err(why) = line.send(&to, &bytes) {
                    self.status = why;
                }
            }
            Err(e) => self.status = e.says(),
        }
    }
}

impl Default for Square {
    fn default() -> Square {
        Square::new()
    }
}
