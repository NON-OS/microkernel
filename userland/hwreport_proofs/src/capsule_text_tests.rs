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

//! capsule_hwreport byte reads: the measured-table records, the SMBIOS
//! line from the log tail and the bandwidth arithmetic.

use crate::pure::rate::mb_per_s;
use crate::pure::records::{records, Ragged};
use crate::pure::smbios::line;
use nonos_hwreport::acpi::RECORD_LEN;

#[test]
fn every_length_up_to_five_records() {
    for len in 0..=5 * RECORD_LEN + 1 {
        let b = vec![0xA5u8; len];
        match records(&b) {
            Ok(it) => {
                assert_eq!(len % RECORD_LEN, 0);
                assert_eq!(it.len(), len / RECORD_LEN);
            }
            Err(Ragged(n)) => {
                assert_ne!(len % RECORD_LEN, 0);
                assert_eq!(n, len);
            }
        }
    }
}

const SMB: &[u8] =
    b"[SMBIOS] 3.0 QEMU Standard PC (Q35 + ICH9, 2009), BIOS 0.0.0 (02/06/2015), chassis 1";

#[test]
fn the_smbios_line_is_the_last_whole_one() {
    let joined = |parts: &[&[u8]]| parts.concat();
    assert_eq!(line(b""), None);
    assert_eq!(line(SMB), None, "a line the log has not ended");
    assert_eq!(line(&joined(&[SMB, b"\n"])), Some(SMB));
    assert_eq!(line(&joined(&[b"[ACPI] x\n", SMB, b"\n[CENSUS] y\n"])), Some(SMB));
    assert_eq!(
        line(&joined(&[SMB, b"\n", b"[SMBIOS] 3.1 later"])),
        Some(SMB),
        "the cut one is not taken"
    );
    let later: &[u8] = b"[SMBIOS] 3.1 later";
    assert_eq!(line(&joined(&[SMB, b"\n", later, b"\n"])), Some(later));
    assert_eq!(line(&joined(&[b"x ", SMB, b"\n"])), None, "only at a line's start");
    assert_eq!(line(b"[SMBIOS]\n"), None, "the prefix has its space");
}

#[test]
fn every_cut_of_a_log_around_the_line() {
    let log = [b"[ACPI] tables\n".as_slice(), SMB, b"\n[CENSUS] summary\n"].concat();
    let end = 14 + SMB.len();
    for cut in 0..=log.len() {
        let want = (cut > end).then_some(SMB);
        assert_eq!(line(&log[..cut]), want, "cut {cut}");
    }
}

#[test]
fn bandwidth_is_the_integer_quotient() {
    assert_eq!(mb_per_s(0, 10), None);
    assert_eq!(mb_per_s(10, 0), None);
    assert_eq!(mb_per_s(64 << 20, 10), Some(6710));
    assert_eq!(mb_per_s(1_000_000, 1000), Some(1));
    assert_eq!(mb_per_s(999_999, 1000), Some(0));
    assert_eq!(mb_per_s(u64::MAX, 1), Some(u64::MAX / 1000));
    for bytes in (0..=4_000_000u64).step_by(99_991) {
        for ms in 1..=50u64 {
            let want = (bytes != 0).then(|| bytes * 1000 / ms / 1_000_000);
            assert_eq!(mb_per_s(bytes, ms), want, "{bytes} {ms}");
        }
    }
}
