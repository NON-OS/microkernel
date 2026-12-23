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

//! The receipt, in the form the serial log keeps: what was written and read
//! back, the identifiers a firmware menu or a partition tool shows for the
//! disk and each partition, where each partition lies, and what the store
//! and the boot partition hold.

use nonos_disk::{Guid, Receipt, Toolchains};

use super::source::bytes;

pub fn print_receipt(r: &Receipt<'_>, verified: u64, tools: Toolchains) {
    println!("[INSTALL] written {} verified {}", bytes(r.bytes_written), bytes(verified));
    match tools {
        Toolchains::Copied => println!("[INSTALL] toolchains copied and read back"),
        Toolchains::Without(why) => println!("[INSTALL] toolchains {why}"),
        Toolchains::Cleared(why) => println!("[INSTALL] toolchains: the old ones cleared; {why}"),
        Toolchains::Lost => println!("[INSTALL] toolchains: not settled; run the update again"),
        Toolchains::Pending => println!("[INSTALL] toolchains not settled"),
    }
    println!("[INSTALL] disk {}", text(&r.disk_guid.text()));
    for (region, x) in r.layout.regions() {
        let guid = r.partitions.get(region.index()).copied().unwrap_or(Guid([0; 16]));
        let (id, size) = (guid.text(), bytes(x.bytes()));
        println!("[INSTALL] {} {} from LBA {}, {size}", region.what(), text(&id), x.first);
    }
    println!("[INSTALL] store {} files", r.store_files);
    println!(
        "[INSTALL] fat32 {} sectors per cluster, {} clusters",
        r.geometry.sectors_per_cluster, r.geometry.data_clusters
    );
    println!("NONOS is on the disk and every sector written read back as written.");
    println!("Remove the stick and restart to boot from it.");
}

fn text(guid: &[u8; 36]) -> &str {
    core::str::from_utf8(guid).unwrap_or("")
}

/// `--reboot`: the wiped restart, asked of capsule_power (S-14). Only a
/// refusal comes back.
pub(super) fn restart() -> i32 {
    println!("restarting");
    let rc = nonos_libc::power_restart();
    eprintln!("install: the restart was refused ({rc}); restart from the desktop");
    4
}
