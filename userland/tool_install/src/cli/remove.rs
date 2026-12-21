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

//! Removing NØNOS from a disk: find it by its word, say what is cleared,
//! take the word typed back, clear and flush (`nonos_disk::remove`). A disk
//! whose table is not the installer's alone is refused before the prompt.
//! The disk this machine booted from is never listed (`scan`), so a running
//! system does not remove itself.

use std::io::{BufRead, Write};

use nonos_blk_client::{scan, DeviceSink};
use nonos_disk::{removal, remove};

use super::pick::pick;

pub fn run(word: &str, yes: bool) -> i32 {
    let disks = scan();
    let d = match pick(&disks, word) {
        Ok(at) => &disks[at],
        Err(code) => return code,
    };
    let Some(device) = d.device else {
        let why = d.fault.as_deref().unwrap_or("it has no working driver");
        eprintln!("install: that disk is not offered: {why}");
        return 2;
    };
    let mut sink = DeviceSink { device };
    let plan = match removal(&mut sink) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("install: {e}");
            return 3;
        }
    };
    println!("disk         {}", super::list::line(d));
    println!("clears       {} sectors: both partition tables, the boot sectors of", plan.sectors());
    println!("             its ESP, the store header, the disk plan and key header,");
    println!("             and the header ring of the data volume");
    println!("keeps        every other sector as it is: this is not a secure wipe");
    if !yes && !confirmed(word) {
        return 0;
    }
    match remove(&mut sink) {
        Ok(r) => {
            println!(
                "removed: {} sectors cleared; this disk no longer starts NONOS",
                r.sectors_cleared
            );
            println!("the firmware boot entry NONOS added stays; firmware skips it to the next");
            0
        }
        Err(e) => {
            eprintln!("install: removal stopped: {e}; run install remove {word} again");
            3
        }
    }
}

fn confirmed(word: &str) -> bool {
    print!("type {word} to remove NONOS from it, anything else to stop: ");
    let _ = std::io::stdout().flush();
    let mut typed = String::new();
    if std::io::stdin().lock().read_line(&mut typed).is_err() || typed.trim() != word {
        println!("not confirmed; nothing written");
        return false;
    }
    true
}
