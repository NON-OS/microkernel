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

//! The model drive of the `nvme_write` fuzz target: it keeps what is written
//! to it and answers the client's identify, capacity, read and write requests,
//! with a bad reply where the run of bad bytes says.

use std::collections::BTreeMap;

use crate::hardware::nvme::error::DriverNvmeError as E;

pub const BUFFER: u64 = 64 * 512;

/// The byte the drive held at `i` before the write.
pub fn byte_at(i: u64) -> u8 {
    (i ^ (i >> 9) ^ (i >> 17)).wrapping_mul(0x9E) as u8
}

pub fn lifted(status: i32) -> E {
    match status {
        -22 => E::InvalidArgument,
        -6 => E::OutOfRange,
        -19 => E::Unsupported,
        -90 => E::OversizedRequest,
        _ => E::DeviceFailure,
    }
}

#[derive(Default)]
pub struct Drive {
    lba: u32,
    mdts: u8,
    bad: Vec<u8>,
    sent: usize,
    pub kept: BTreeMap<u64, Vec<u8>>,
    pub commands: Vec<(bool, u64, u32)>,
    pub first_bad: Option<E>,
}

impl Drive {
    pub fn new(lba: u32, mdts: u8, bad: &[u8]) -> Self {
        Drive { lba, mdts, bad: bad.to_vec(), ..Drive::default() }
    }

    pub fn answer(&mut self, req: &[u8]) -> (i32, Vec<u8>) {
        let (op, body) = (u16::from_le_bytes([req[0], req[1]]), &req[2..]);
        // Identify namespace, identify controller, capacity, read, write.
        match op {
            4 => (0, [&[0u8; 28][..], &self.lba.to_le_bytes(), &[0; 4]].concat()),
            3 => (0, [&[0u8; 82][..], &[self.mdts], &[0; 5]].concat()),
            6 => (0, u64::MAX.to_le_bytes().to_vec()),
            7 | 8 => self.command(op == 8, body),
            _ => panic!("op {op} in a write"),
        }
    }

    fn lba_bytes(&self, lba: u64) -> Vec<u8> {
        let ls = u64::from(self.lba);
        self.kept
            .get(&lba)
            .cloned()
            .unwrap_or_else(|| (lba * ls..(lba + 1) * ls).map(byte_at).collect())
    }

    fn command(&mut self, write: bool, body: &[u8]) -> (i32, Vec<u8>) {
        let lba = u64::from_le_bytes(body[..8].try_into().unwrap());
        let count = u32::from_le_bytes(body[8..12].try_into().unwrap());
        let ls = self.lba as usize;
        assert!(count >= 1 && count as usize * ls <= BUFFER as usize, "a command of {count} LBAs");
        self.commands.push((write, lba, count));
        let h = self.bad.get(self.sent).copied().unwrap_or(0);
        self.sent += 1;
        if h & 1 == 1 {
            let s = -i32::from(h >> 1) - 1;
            self.first_bad.get_or_insert(lifted(s));
            return (s, Vec::new());
        }
        if write {
            let data = &body[12..];
            assert_eq!(data.len(), count as usize * ls, "a write of other than its LBAs' bytes");
            for (k, block) in data.chunks(ls).enumerate() {
                self.kept.insert(lba + k as u64, block.to_vec());
            }
            return (0, Vec::new());
        }
        let mut bytes: Vec<u8> =
            (lba..lba + u64::from(count)).flat_map(|l| self.lba_bytes(l)).collect();
        if h != 0 {
            bytes.resize(
                bytes.len() - 1
                    + usize::from(h & 2) * usize::from(h >> 2)
                    + 2 * usize::from(h & 2 == 0),
                0,
            );
            self.first_bad.get_or_insert(E::ProtocolMismatch);
        }
        (0, bytes)
    }
}
