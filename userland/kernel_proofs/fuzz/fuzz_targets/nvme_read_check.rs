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

//! The drive and checks of the `nvme_read` fuzz target: a model drive that
//! answers the client's identify, capacity and read requests, and what a
//! sector read must give by an independent reading.

use crate::nvme::client::read_blocks;
use crate::nvme::error::DriverNvmeError as E;

const BUFFER: u64 = 64 * 512;

fn byte_at(i: u64) -> u8 {
    (i ^ (i >> 9) ^ (i >> 17)).wrapping_mul(0x9E) as u8
}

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
    pub reads: Vec<(u64, u32)>,
    pub first_bad: Option<E>,
}

impl Drive {
    pub fn answer(&mut self, req: &[u8]) -> (i32, Vec<u8>) {
        let (op, body) = (u16::from_le_bytes([req[0], req[1]]), &req[2..]);
        match op {
            // Identify namespace, identify controller, capacity, read, write.
            4 => {
                let mut ns = vec![0u8; 36];
                ns[28..32].copy_from_slice(&self.lba.to_le_bytes());
                (0, ns)
            }
            3 => (0, [&[0u8; 82][..], &[self.mdts], &[0; 5]].concat()),
            6 => (0, u64::MAX.to_le_bytes().to_vec()),
            7 => self.read(body),
            8 => panic!("a write in a read"),
            _ => panic!("op {op} in a read"),
        }
    }

    fn read(&mut self, body: &[u8]) -> (i32, Vec<u8>) {
        let lba = u64::from_le_bytes(body[..8].try_into().unwrap());
        let count = u32::from_le_bytes(body[8..12].try_into().unwrap());
        let ls = u64::from(self.lba);
        assert!(count >= 1 && u64::from(count) * ls <= BUFFER, "a read of {count} LBAs");
        let mut bytes: Vec<u8> = (lba * ls..(lba + u64::from(count)) * ls).map(byte_at).collect();
        let h = self.bad.get(self.reads.len()).copied().unwrap_or(0);
        self.reads.push((lba, count));
        match h {
            0 => return (0, bytes),
            h if h & 1 == 1 => {
                let s = -i32::from(h >> 1) - 1;
                self.first_bad.get_or_insert(lifted(s));
                return (s, bytes);
            }
            h if h & 2 == 2 => bytes.truncate(bytes.len() - usize::from(h >> 2) - 1),
            h => bytes.resize(bytes.len() + usize::from(h >> 2) + 1, 0),
        }
        self.first_bad.get_or_insert(E::ProtocolMismatch);
        (0, bytes)
    }
}

pub fn run(ls: u8, mdts: u8, sector: u64, nsect: usize, bad: &[u8]) {
    // Under the high bit, an LBA size the client must refuse may come back.
    let odd = [0, 256, 768, 4097, 1 << 16, 1 << 20, u32::MAX, 1 << 31];
    let lba = if ls & 0x80 != 0 { odd[usize::from(ls & 7)] } else { 512 << (ls % 7) };
    let drive = Drive { lba, mdts, bad: bad.to_vec(), ..Drive::default() };
    crate::DRIVE.with(|d| *d.borrow_mut() = drive);
    let len = nsect * 512;
    let mut out = vec![0x5Au8; len];
    let got = read_blocks(sector, &mut out);
    let (reads, first_bad) = crate::DRIVE.with(|d| {
        let d = d.borrow();
        (d.reads.clone(), d.first_bad)
    });
    let ok_size = lba.is_power_of_two() && (512..=BUFFER as u32).contains(&lba);
    let limit =
        if mdts == 0 || u32::from(mdts) + 12 >= 64 { BUFFER } else { BUFFER.min(1 << (mdts + 12)) };
    let per = if ok_size { limit / u64::from(lba) } else { 0 };
    let want = match (len, ok_size, per) {
        (0, ..) => Err(E::InvalidArgument),
        (_, false, _) | (_, _, 0) => Err(E::Unsupported),
        _ => first_bad.map_or(Ok(()), Err),
    };
    assert_eq!(got, want, "a read of {nsect} sectors at {sector} on {lba}-byte LBAs");
    assert!(reads.iter().all(|&(_, n)| u64::from(n) <= per), "a read past MDTS");
    if got.is_ok() && len > 0 {
        let (start, ls) = (sector * 512, u64::from(lba));
        let lbas: Vec<u64> = reads.iter().flat_map(|&(l, n)| l..l + u64::from(n)).collect();
        let touched: Vec<u64> = (start / ls..(start + len as u64).div_ceil(ls)).collect();
        assert_eq!(lbas, touched, "the LBAs the sectors touch, each once, in order");
        let want: Vec<u8> = (start..start + len as u64).map(byte_at).collect();
        assert!(out == want, "the drive's bytes");
    }
}
