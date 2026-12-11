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

//! The report, read from the kernel in one pass and written in the order
//! the format lists its kinds.

use alloc::vec;
use alloc::vec::Vec;

use nonos_hwreport::report::Report;

use crate::failed::Failed;
use crate::pure::boot::{profile, unconfined};
use crate::pure::records::{records, Ragged};
use crate::pure::{drivers, smbios};
use crate::read::{bench, boot, cpu, devices, kernel, tpm};

const REPORT_ROOM: usize = 64 * 1024;
pub(crate) const GIT_SHA: &[u8] = env!("HWREPORT_GIT_SHA").as_bytes();

pub fn report(bench_buf: &mut [u8]) -> Result<Vec<u8>, Failed> {
    let flags = boot::flags().map_err(Failed::ProcStat)?;
    let acpi = kernel::acpi().map_err(Failed::Acpi)?;
    let tables = records(&acpi).map_err(|Ragged(n)| Failed::AcpiRagged(n))?;
    let census = kernel::census().map_err(Failed::Census)?;
    if census.is_empty() {
        return Err(Failed::CensusNotSaid);
    }
    let log = kernel::log_tail().map_err(Failed::LogTail)?;
    let pci = devices::pci().map_err(Failed::Devices)?;
    let tpm = tpm::tpm().map_err(Failed::Tpm)?;

    let mut out = vec![0u8; REPORT_ROOM];
    let mut r = Report::new(&mut out, GIT_SHA, profile(flags), unconfined(flags));
    for f in &pci {
        r.pci(f);
    }
    for t in tables {
        r.acpi(t);
    }
    for line in census.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
        if !r.census(line) {
            r.log(line);
        }
    }
    if let Some(c) = cpu::cpu() {
        r.cpu(&c);
    }
    if let Some(t) = tpm {
        r.tpm(&t);
    }
    drivers::each(&log, |d| {
        r.driver(&d);
    });
    for b in bench::memory(bench_buf).into_iter().flatten() {
        r.bench(&b);
    }
    let mut firmware = [0u8; 1024];
    if let Some(line) = smbios::line(&log).and_then(|l| smbios::year_only(l, &mut firmware)) {
        r.log(line);
    }
    let (len, _cut) = r.finish();
    out.truncate(len);
    Ok(out)
}
