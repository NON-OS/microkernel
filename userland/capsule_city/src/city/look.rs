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
//! One look at the machine: the process table, the attestation registry and
//! the log tail of the kernel, each read into a buffer that grows when the
//! kernel says it is too small, then handed to city_sense. Between looks the
//! table alone is read again at each tick, so a process that starts or ends
//! is looked at in the frame it happens, not up to a second later.

use alloc::vec;
use alloc::vec::Vec;

use city_sense::procstat::{presence, ENTRY_LEN, HEADER_LEN};
use city_sense::{Found, Sense};
use nonos_eventlog::{LogError, LogWriter};
use nonos_libc::{mk_attest_entries, mk_log_tail, slice::bytes::proc_stat_into};

/// ENOMEM: the registry would not fit.
const ENOMEM: i64 = -12;
/// The most the registry and the tail are given room for.
const REGISTRY_MAX: usize = 45 * 4096;
const TAIL_LEN: usize = city_sense::tail::KEPT;

pub struct Eyes {
    sense: Sense,
    table: Vec<u8>,
    /// The live pids of the table the last look read.
    seen: Option<Vec<u32>>,
    registry: Vec<u8>,
    tail: Vec<u8>,
}

impl Eyes {
    pub fn new() -> Eyes {
        Eyes {
            sense: Sense::new(),
            table: Vec::new(),
            seen: None,
            registry: vec![0; 45 * 256],
            tail: vec![0; TAIL_LEN],
        }
    }

    pub fn look(&mut self, log: &mut LogWriter, t_ms: u64) -> Result<Found, LogError> {
        let table = self.table();
        self.seen = presence(&self.table[..table]);
        let registry = self.registry();
        let tail = mk_log_tail(&mut self.tail);
        let tail = (tail >= 0).then(|| &self.tail[..tail as usize]);
        self.sense.look(log, t_ms, &self.table[..table], &self.registry[..registry], tail)
    }

    /// Whether a process has started or ended since the last look: the table
    /// read again and its live pids held to those the look saw.
    pub fn moved(&mut self) -> bool {
        let table = self.table();
        presence(&self.table[..table]) != self.seen
    }

    /// The bytes of the table: room for every pid the kernel counts and a few
    /// more for any born between the two calls.
    fn table(&mut self) -> usize {
        let count = proc_stat_into(&mut []).max(0) as usize + 16;
        self.table.resize(HEADER_LEN + count * ENTRY_LEN, 0);
        if proc_stat_into(&mut self.table[..]) < 0 {
            return 0;
        }
        self.table.len()
    }

    /// The registry bytes, or none without AttestRead.
    fn registry(&mut self) -> usize {
        loop {
            match mk_attest_entries(&mut self.registry) {
                ENOMEM if self.registry.len() < REGISTRY_MAX => {
                    let more = (self.registry.len() * 2).min(REGISTRY_MAX);
                    self.registry.resize(more, 0);
                }
                n if n >= 0 => return n as usize,
                _ => return 0,
            }
        }
    }
}
