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

//! The command layer every SCSI host driver shares, under an adapter whose
//! target answers each command with whatever the input says: a fault or a
//! status, sense bytes, a residual and the data. A probe and a read never
//! panic and always end: each command is tried at most TRIES times. A disk
//! the probe keeps has a block size the layer serves, a serial of printable
//! text with no padding at its start or uncut end, and a read of it is the length asked.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_scsi::capacity::usable_block;
use nonos_scsi::disk::{probe, read, TRIES};
use nonos_scsi::hba::{Addr, Dir, Fault, Hba, Outcome, SENSE_MAX};
use nonos_scsi::status::{BUSY, CHECK_CONDITION, GOOD};

const STATUSES: [u8; 4] = [GOOD, CHECK_CONDITION, BUSY, 0x28];
const FAULTS: [Fault; 5] =
    [Fault::NoTarget, Fault::Reset, Fault::Busy, Fault::Timeout, Fault::Failed];

struct Target<'a> {
    input: &'a [u8],
    buf: [u8; 4096],
    calls: u32,
}

impl Target<'_> {
    fn take(&mut self, n: usize) -> &[u8] {
        let (now, rest) = self.input.split_at(n.min(self.input.len()));
        self.input = rest;
        now
    }
}

impl Hba for Target<'_> {
    fn buffer(&mut self) -> &mut [u8] {
        &mut self.buf
    }

    fn exec(&mut self, _: Addr, _: &[u8], dir: Dir, len: usize) -> Result<Outcome, Fault> {
        self.calls += 1;
        let how = self.take(1).first().copied().unwrap_or(0);
        if how & 0x80 != 0 {
            return Err(FAULTS[usize::from(how) % FAULTS.len()]);
        }
        let mut o = Outcome::good();
        o.status = STATUSES[usize::from(how) % STATUSES.len()];
        if o.status == CHECK_CONDITION {
            let n = usize::from(self.take(1).first().copied().unwrap_or(0)) % (SENSE_MAX + 1);
            let sense = self.take(n).to_vec();
            o.sense[..sense.len()].copy_from_slice(&sense);
            o.sense_len = sense.len();
        }
        o.residual = u32::from(self.take(1).first().copied().unwrap_or(0) & 0x0F);
        if dir == Dir::In {
            let data = self.take(len).to_vec();
            self.buf[..data.len()].copy_from_slice(&data);
        }
        Ok(o)
    }
}

fuzz_target!(|data: &[u8]| {
    let mut t = Target { input: data, buf: [0; 4096], calls: 0 };
    let Ok(d) = probe(&mut t, Addr { target: 0, lun: 0 }) else { return };
    // Inquiry, serial, ready, two capacities and mode sense, each tried at most TRIES times.
    assert!(t.calls <= 6 * TRIES, "a probe that does not end");
    if d.medium {
        assert!(usable_block(d.block_bytes) && d.blocks > 0);
    }
    let serial = &d.serial[..d.serial_len];
    assert!(serial.iter().all(|c| (0x20..=0x7e).contains(c)), "a serial that is not text");
    // A serial longer than the disk keeps is cut there, so only its start
    // and an end not cut are free of padding.
    let cut = d.serial_len == d.serial.len();
    assert!(
        serial.first() != Some(&b' ') && (cut || serial.last() != Some(&b' ')),
        "a padded serial"
    );
    let (lba, count) = (u64::from(t.calls), 1 + u32::from(t.calls % 4));
    if let Ok(n) = read(&mut t, &d, lba, count) {
        assert_eq!(n, count as usize * d.block_bytes as usize);
    }
});
