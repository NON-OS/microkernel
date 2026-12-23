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

//! The drive and checks of the `nvme_lent` fuzz target: a model drive that
//! answers the client's identify, capacity and lent read requests, and the
//! commands a lent read must send, by an independent reading.

use crate::nvme::client::read_at;
use crate::nvme::error::DriverNvmeError as E;

const BUFFER: u64 = 64 * 512;
const PAGE: u64 = 4096;

fn lifted(status: i32) -> E {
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
    sent: Vec<(u64, u32, u64)>,
}

impl Drive {
    pub fn answer(&mut self, req: &[u8]) -> (i32, Vec<u8>) {
        let (op, body) = (u16::from_le_bytes([req[0], req[1]]), &req[2..]);
        // Identify namespace, identify controller, capacity, lent read.
        match op {
            4 => (0, [&[0u8; 28][..], &self.lba.to_le_bytes(), &[0; 4]].concat()),
            3 => (0, [&[0u8; 82][..], &[self.mdts], &[0; 5]].concat()),
            6 => (0, u64::MAX.to_le_bytes().to_vec()),
            11 => {
                let word = |at: usize| u64::from_le_bytes(body[at..at + 8].try_into().unwrap());
                let count = u32::from_le_bytes(body[8..12].try_into().unwrap());
                let h = self.bad.get(self.sent.len()).copied().unwrap_or(0);
                self.sent.push((word(0), count, word(12)));
                match h {
                    0 => (0, Vec::new()),
                    h if h & 1 == 1 => (-i32::from(h >> 1) - 1, Vec::new()),
                    h => (0, vec![h; usize::from(h >> 1)]),
                }
            }
            _ => panic!("op {op} in a lent read"),
        }
    }
}

pub fn run(head: &[u8; 14], bad: &[u8]) {
    let [ls, mdts, flags, rest @ ..] = *head;
    let odd = [0, 256, 768, 4097, 1 << 16, 1 << 20, u32::MAX, 1 << 31];
    let lba = if ls & 0x80 != 0 { odd[usize::from(ls & 7)] } else { 512 << (ls % 7) };
    let word = |at: usize| u32::from_le_bytes(rest[at..at + 4].try_into().unwrap());
    // Under the flag bits: a sector near the top, a stray byte, an address off
    // a page, and an address near the top of the space.
    let sector = u64::from(word(0)) | if flags & 1 != 0 { 0xFFFF_FFFF << 32 } else { 0 };
    let bytes =
        usize::from(u16::from_le_bytes([rest[4], rest[5]])) * 512 + usize::from(flags >> 1 & 1);
    let mut iova = u64::from(word(6)) * PAGE + if flags & 4 != 0 { u64::from(rest[10]) } else { 0 };
    if flags & 8 != 0 {
        iova = (u64::MAX - iova) & !(PAGE - 1);
    }
    crate::DRIVE
        .with(|d| *d.borrow_mut() = Drive { lba, mdts, bad: bad.to_vec(), ..Drive::default() });
    let got = read_at(sector, bytes, iova);
    let sent = crate::DRIVE.with(|d| std::mem::take(&mut d.borrow_mut().sent));
    let ok_size = lba.is_power_of_two() && (512..=BUFFER as u32).contains(&lba);
    let limit =
        if mdts == 0 || u32::from(mdts) + 12 >= 64 { BUFFER } else { BUFFER.min(1 << (mdts + 12)) };
    let per = if ok_size { limit / u64::from(lba) } else { 0 };
    let ls = u64::from(lba);
    let mut want_sent = Vec::new();
    let want = if bytes == 0 || bytes % 512 != 0 || iova % PAGE != 0 {
        Err(E::InvalidArgument)
    } else if per == 0 {
        Err(E::Unsupported)
    } else {
        match sector.checked_mul(512).and_then(|s| s.checked_add(bytes as u64).map(|e| (s, e))) {
            None => Err(E::OutOfRange),
            Some((start, end)) if start % ls != 0 || end % ls != 0 => Err(E::InvalidArgument),
            Some((start, end)) => {
                let (first, n) = (start / ls, (end - start) / ls);
                let mut end_with = Ok(());
                for k in (0..n).step_by(per as usize) {
                    let at = match iova.checked_add(k * ls) {
                        None => Err(E::OutOfRange),
                        Some(at) if at % PAGE != 0 => Err(E::InvalidArgument),
                        Some(at) => Ok(at),
                    };
                    let Ok(at) = at.inspect_err(|&e| end_with = Err(e)) else { break };
                    want_sent.push((first + k, per.min(n - k) as u32, at));
                    let h = bad.get(want_sent.len() - 1).copied().unwrap_or(0);
                    if h != 0 {
                        let s = -i32::from(h >> 1) - 1;
                        end_with = Err(if h & 1 == 1 { lifted(s) } else { E::ProtocolMismatch });
                        break;
                    }
                }
                end_with
            }
        }
    };
    assert_eq!(got, want, "a lent read of {bytes} bytes at sector {sector} to {iova:#x}");
    assert_eq!(sent, want_sent, "the commands of a lent read on {lba}-byte LBAs");
}
