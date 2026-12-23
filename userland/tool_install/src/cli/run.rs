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

//! The write and the read-back, in steps, with a line every ten percent so
//! a serial log of the run stays short. On failure the exit code the
//! command should end with, the reason and the disk's state already printed.

use nonos_blk_client::{KernelTools, TargetDisk};
use nonos_disk::{Install, InstallProgress, Planned, Receipt, Toolchains, Verifier, WriteError};

use super::stopped::stopped_text;

const STEP: usize = 4 << 20;

type Written<'a> = (Box<Receipt<'a>>, u64, Toolchains);

pub fn write_and_verify(target: TargetDisk, planned: Planned<'_>) -> Result<Written<'_>, i32> {
    let mut install = Install::new(planned, target).map_err(|e| {
        eprintln!("install: {e}; nothing written");
        3
    })?;
    let (mut wrote, mut copied, mut read) = (0, 0, 0);
    let receipt = loop {
        match install.step(&mut KernelTools, STEP) {
            Ok(InstallProgress::Writing { done, total }) => {
                tick(done, total, "writing", &mut wrote)
            }
            Ok(InstallProgress::Copying { done, total }) => {
                tick(done, total, "copying toolchains", &mut copied)
            }
            Ok(InstallProgress::ToolsLanded) => println!("toolchains copied and read back"),
            Ok(InstallProgress::ToolsDropped(why)) => println!("toolchains left out: {why}"),
            Ok(InstallProgress::ToolsCleared(why)) => println!("toolchains cleared: {why}"),
            Ok(InstallProgress::TableWritten) => println!("partition table written"),
            Ok(InstallProgress::Done(r)) => break r,
            Err(e) => {
                eprintln!("install: write failed: {e}; {}", stopped_text(e, install.sent_any()));
                return Err(3);
            }
        }
    };
    let mut v = Verifier::new(&receipt);
    let total = v.total_bytes();
    loop {
        match install.verify_step(&mut v, STEP) {
            Ok(true) => tick(v.checked, total, "reading back", &mut read),
            Ok(false) => break,
            Err(e @ WriteError::TargetChanged) => {
                eprintln!("install: read-back failed: {e}; {}", stopped_text(e, true));
                return Err(4);
            }
            Err(e) => {
                let at = match e {
                    WriteError::Mismatch { lba } => receipt.layout.what_is_at(lba),
                    _ => "the transfer",
                };
                eprintln!("install: read-back failed: {e}, in {at}; do not boot this disk");
                return Err(4);
            }
        }
    }
    Ok((receipt, v.checked, install.toolchains()))
}

// A line each time the count passes a tenth; `shown` is the last tenth
// printed, so a count that stays at its end prints it once.
fn tick(done: u64, total: u64, what: &str, shown: &mut u64) {
    if total == 0 {
        return;
    }
    let pct = done.saturating_mul(100) / total;
    if pct / 10 != *shown {
        *shown = pct / 10;
        println!("{what} {pct:>3}%");
    }
}
