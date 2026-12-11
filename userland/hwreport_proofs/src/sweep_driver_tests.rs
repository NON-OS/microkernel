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

//! A seeded sweep over boot logs with driver lines: MACs, addresses, UUIDs,
//! serials and TPM material (certificates as DER, PEM and hex, quotes, key
//! digests) planted beside, inside and in place of the lines the kernel
//! writes for a driver. The log goes through the reader of the capsule into
//! driver lines and, line by line, into log lines. Every report parses, and
//! no planted value is found in one.

use nonos_hwreport::parse::check;
use nonos_hwreport::report::Report;

use crate::pure::drivers::each;
use crate::rng::Rng;
use crate::sweep_gen::line;
use crate::sweep_tpm_gen::tpm_material;

const DRIVERS: [(&str, &str); 3] =
    [("VIRTIO-BLK", "1af4:1001"), ("E1000E", "8086:15b8"), ("VMWARE_SVGA", "15ad:0405")];

fn spawn_line(rng: &mut Rng, prefix: &str, secret: &str) -> String {
    match rng.below(5) {
        0 => format!("[DRIVER-{prefix}] capsule spawned"),
        1 => format!("[ERROR] DRIVER-{prefix}: {secret}"),
        2 => format!("[ERROR] DRIVER-{prefix}: capsule ELF load failed {secret}"),
        3 => format!("[WARN] DRIVER-{prefix}: ended again after {secret}"),
        _ => format!("[DRIVER-{prefix}] {secret}, not spawned"),
    }
}

fn found(report: &[u8], value: &[u8]) -> bool {
    report.windows(value.len()).any(|w| w == value)
}

#[test]
fn no_planted_value_survives_beside_driver_lines_and_every_report_parses() {
    let mut rng = Rng::new(0xd51e_5eed);
    let mut drivers_seen = 0;
    for round in 0..10_000 {
        let (mut text, mut binary) = (Vec::new(), Vec::new());
        let mut log: Vec<Vec<u8>> = Vec::new();
        for _ in 0..1 + rng.below(6) {
            let (prefix, id) = DRIVERS[rng.below(DRIVERS.len())];
            let label = prefix.to_ascii_lowercase().replace('-', "_");
            let mut planted = Vec::new();
            let secret = line(&mut rng, &mut planted);
            log.push(format!("[HW] {id} 01/00 driven by driver_{label}").into_bytes());
            log.push(spawn_line(&mut rng, prefix, &secret).into_bytes());
            if rng.below(4) == 0 {
                let s = line(&mut rng, &mut planted);
                log.push(format!("[HW] {id} 01/00 driven by driver_{s}").into_bytes());
                log.push(format!("[DRIVER-{s}] capsule spawned").into_bytes());
            }
            let tpm = tpm_material(&mut rng, &secret);
            log.extend(tpm.lines);
            text.extend(planted);
            text.extend(tpm.text);
            binary.extend(tpm.binary);
        }
        let tail: Vec<u8> = log.join(&b'\n').into_iter().chain([b'\n']).collect();
        let mut buf = vec![0u8; 16 * 1024];
        let mut r = Report::new(&mut buf, b"3a0b048ba", b"standard-dev", false);
        each(&tail, |d| {
            drivers_seen += usize::from(r.driver(&d));
        });
        for l in &log {
            r.log(l);
        }
        let (len, _) = r.finish();
        let report = &buf[..len];
        let shown = String::from_utf8_lossy(report);
        check(report).unwrap_or_else(|e| panic!("round {round}: {e:?}\n{shown}"));
        for s in &text {
            assert!(!found(report, s.as_bytes()), "round {round}: {s} in\n{shown}");
        }
        for b in &binary {
            assert!(b.windows(16).all(|w| !found(report, w)), "round {round}: binary in\n{shown}");
        }
    }
    assert!(drivers_seen > 10_000, "the sweep wrote driver lines: {drivers_seen}");
}
