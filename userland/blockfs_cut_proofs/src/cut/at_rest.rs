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

//! Nothing written to the volume reaches the disk as plaintext. Files with
//! marked names and contents are written, one is then removed, and every
//! sector the volume sent is searched for any 16-byte run of the marks: a
//! disk read on another machine, which holds the sectors and not the key,
//! sees none. The same disk mounted under another key opens nothing.

use super::volume::{forget_reclaim, one_at_a_time, restart, KEY, SECTORS};
use crate::disk::{self, Disk};
use crate::fs::blockfs::{self, MODE_DIR, MODE_FILE};

const MARK: &[u8] = b"NONOS-AT-REST-PLAINTEXT-MARK-";
const NAMES: [&[u8]; 3] = [b"/secret-folder", b"/secret-folder/plain-name.txt", b"/gone-later.txt"];

/// Every 16-byte run of `needle`, so a mark cut across blocks still counts.
fn runs(needle: &[u8]) -> Vec<&[u8]> {
    needle.windows(16.min(needle.len())).collect()
}

/// The disk as one byte string, sector by sector in order.
fn platter(d: &Disk) -> Vec<u8> {
    let mut lbas: Vec<_> = d.image.keys().copied().collect();
    lbas.sort_unstable();
    lbas.iter().flat_map(|l| d.image[l].iter().copied()).collect()
}

fn written() -> Disk {
    restart(Disk { sectors: SECTORS, ..Disk::default() });
    let mut mount = blockfs::format(&KEY, [7; 16]).expect("format");
    forget_reclaim(&mount);
    let body = MARK.repeat(300);
    blockfs::create_path(&KEY, &mut mount, NAMES[0], MODE_DIR).expect("mkdir");
    for name in &NAMES[1..] {
        blockfs::create_path(&KEY, &mut mount, name, MODE_FILE).expect("create");
        blockfs::write_path(&KEY, &mut mount, name, &body).expect("write");
    }
    blockfs::unlink_path(&KEY, &mount, NAMES[2]).expect("unlink");
    let mut back = vec![0u8; body.len()];
    let n = blockfs::read_path(&KEY, &mount, NAMES[1], &mut back).expect("read");
    assert_eq!(&back[..n], &body[..], "the volume reads back what was written");
    disk::take()
}

#[test]
fn no_name_or_byte_written_reaches_the_disk_in_plaintext() {
    let _one = one_at_a_time();
    let d = written();
    let all = platter(&d);
    let body = 2 * 300 * MARK.len();
    assert!(all.len() > body, "the volume wrote {} bytes, less than its two bodies", all.len());
    for needle in NAMES.iter().map(|n| &n[1..]).chain([MARK]) {
        for run in runs(needle) {
            let found = all.windows(run.len()).position(|w| w == run);
            assert!(
                found.is_none(),
                "{:?} in plaintext at byte {found:?}",
                String::from_utf8_lossy(run)
            );
        }
    }
}

#[test]
fn the_disk_under_another_key_opens_nothing() {
    let _one = one_at_a_time();
    let d = written();
    restart(Disk {
        sectors: SECTORS,
        image: d.image.clone(),
        events: Vec::new(),
        ..Disk::default()
    });
    assert!(blockfs::mount(&[0xA5; 32]).is_err(), "another key mounted the volume");
    restart(Disk { sectors: SECTORS, image: d.image, events: Vec::new(), ..Disk::default() });
    let mount = blockfs::mount(&KEY).expect("the right key mounts");
    let mut back = vec![0u8; MARK.len()];
    assert!(blockfs::read_path(&KEY, &mount, NAMES[1], &mut back).is_ok());
}
