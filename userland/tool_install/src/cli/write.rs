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

//! The install: find the disk by its word, load the image and what this
//! boot carries, plan the whole disk, with toolchains when the tools gate
//! passes (adr/0024), show it and confirm, write, read back, print the
//! receipt, ask about the TPM, restart if asked. The plan comes first, so a
//! disk too small is refused before a word is typed and what is written was
//! shown.

use nonos_blk_client::{scan, the_one, KernelTools, TargetDisk};
use nonos_disk::{gather, plan_install, ENTROPY_BYTES};
use nonos_libc::crypto_random;

use super::carry::StdVfs;
use super::confirm::confirm;
use super::receipt::print_receipt;
use super::source::Image;

pub fn run(word: &str, yes: bool, reboot: bool) -> i32 {
    let disks = scan();
    let d = match the_one(disks.iter().map(|d| d.confirm_word()), word) {
        Ok(at) => &disks[at],
        Err(0) => {
            eprintln!("install: no disk answers to {word}; run `install` for the list");
            return 2;
        }
        Err(n) => {
            eprintln!("install: {n} disks answer to {word}, so none is chosen; nothing written:");
            for d in disks.iter().filter(|d| d.confirm_word() == word) {
                eprintln!("  {}", super::list::line(d));
            }
            return 2;
        }
    };
    let Some(mut target) = TargetDisk::new(d) else {
        let why = d.fault.as_deref().unwrap_or("it has no working driver");
        eprintln!("install: that disk is not offered: {why}");
        return 2;
    };
    if let Some(why) = d.refusal() {
        eprintln!("install: {why}; nothing written");
        return 2;
    }
    let image = match Image::load() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("install: {e}");
            return 3;
        }
    };
    let mut src = StdVfs::default();
    let carried = gather(&mut src);
    // Files under /linux go only as the image laid them, and the vfs says
    // which those are: a disk written without its answer would lack the
    // files its Linux programs read.
    if let Some(why) = src.laid.refused() {
        eprintln!("install: the files under /linux could not be told from the image ({why}); nothing written");
        return 3;
    }
    let mut entropy = [0u8; ENTROPY_BYTES];
    if crypto_random(entropy.as_mut_ptr(), entropy.len()) < 0 {
        eprintln!("install: the kernel gave no entropy for the disk identifiers");
        return 3;
    }
    let (disk_image, store) = (image.as_disk_image(), carried.store.clone());
    let planned = plan_install(&disk_image, store, entropy, &mut target, &mut KernelTools);
    let planned = match planned {
        Ok(p) => p,
        Err(e) => {
            eprintln!("install: {e}; nothing written");
            return 3;
        }
    };
    if let Some(why) = planned.without {
        println!("toolchains   {why}");
    }
    if !confirm(d, &planned.plan, &carried, word, yes) {
        return 0;
    }
    let (receipt, verified, tools) = match super::run::write_and_verify(target, planned) {
        Ok(r) => r,
        Err(code) => return code,
    };
    print_receipt(&receipt, verified, tools);
    super::tpm_owner::ask();
    if reboot {
        return super::receipt::restart();
    }
    0
}
