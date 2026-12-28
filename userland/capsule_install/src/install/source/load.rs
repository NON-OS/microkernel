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

//! The image, read out of the kernel: the bootloader as the firmware loaded
//! it and the kernel image file as the bootloader verified it, with the
//! records the kernel checks the loader against and the release's approval
//! of the kernel. Both are
//! copied once into memory this capsule owns for the life of the install,
//! and lent to the disk writer from there, which is why they are leaked
//! rather than boxed: the writer's borrows outlive every frame.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_disk::{firmware_to_carry, FirmwareFile, FirmwareSlot, NonosImage};
use nonos_libc::{
    mk_install_source, mk_install_source_size, INSTALL_SOURCE_BOOT_ROOT_RECORD,
    INSTALL_SOURCE_BOOT_TRAILER, INSTALL_SOURCE_FIRMWARE_FIRST, INSTALL_SOURCE_FIRMWARE_LICENCE,
    INSTALL_SOURCE_FLOOR_APPROVAL, INSTALL_SOURCE_KERNEL_APPROVAL, INSTALL_SOURCE_KERNEL_IMAGE,
    INSTALL_SOURCE_LOADER_IMAGE,
};

use crate::install::said::say_line;

/// The loader's configuration as `nonos-mk-esp` writes it. Two lines, and
/// the same two lines on every image the build has ever produced; the
/// kernel does not carry the file, so the installer spells it.
pub const BOOT_CFG: &[u8] = b"timeout=0\ndefault=nonos\n";

const CHUNK: usize = 1 << 20;

pub struct Image {
    pub loader: &'static [u8],
    pub kernel: &'static [u8],
    pub boot_trailer: &'static [u8],
    pub boot_root: &'static [u8],
    pub kernel_approval: Option<&'static [u8]>,
    pub floor_approval: Option<&'static [u8]>,
    /// The firmware package the medium carried, empty when none goes.
    pub firmware: &'static [FirmwareFile<'static>],
}

impl Image {
    pub fn load() -> Result<Image, String> {
        let loader = read_all(INSTALL_SOURCE_LOADER_IMAGE)?;
        let kernel = read_all(INSTALL_SOURCE_KERNEL_IMAGE)?;
        if loader.is_empty() || kernel.is_empty() {
            return Err(String::from("the bootloader did not record the running image"));
        }
        /* An installed disk halts at its first boot without these, so the
         * install stops here, before a disk is touched. */
        let records = [INSTALL_SOURCE_BOOT_TRAILER, INSTALL_SOURCE_BOOT_ROOT_RECORD]
            .map(|kind| read_all(kind).ok().filter(|r| !r.is_empty()));
        let [Some(boot_trailer), Some(boot_root)] = records else {
            return Err(String::from(
                "the bootloader handed over no trailer or boot-root record, and a disk without them would not boot",
            ));
        };
        /* The running image may carry none; the installed one then has none
         * either, and its device secret stays sealed the same way. */
        let kernel_approval =
            read_all(INSTALL_SOURCE_KERNEL_APPROVAL).ok().filter(|a| !a.is_empty());
        /* The same for the floor's approvals: an installed disk carries what
         * the running image carried. */
        let floor_approval = read_all(INSTALL_SOURCE_FLOOR_APPROVAL).ok().filter(|a| !a.is_empty());
        Ok(Image {
            loader: Vec::leak(loader),
            kernel: Vec::leak(kernel),
            boot_trailer: Vec::leak(boot_trailer),
            boot_root: Vec::leak(boot_root),
            kernel_approval: kernel_approval.map(Vec::leak).map(|a| &*a),
            floor_approval: floor_approval.map(Vec::leak).map(|a| &*a),
            firmware: firmware_package(),
        })
    }

    pub fn as_disk_image(&self) -> NonosImage<'static> {
        NonosImage {
            boot_efi: self.loader,
            kernel_bin: self.kernel,
            boot_cfg: BOOT_CFG,
            boot_trailer: self.boot_trailer,
            boot_root: self.boot_root,
            kernel_approval: self.kernel_approval,
            floor_approval: self.floor_approval,
            firmware: self.firmware,
        }
    }
}

/// The package's files and licence as the medium had them, saying on serial
/// each the installed disk goes without; none stops the install.
fn firmware_package() -> &'static [FirmwareFile<'static>] {
    let slots: [FirmwareSlot<'static>; 9] = core::array::from_fn(|i| {
        let kind = match i {
            8 => INSTALL_SOURCE_FIRMWARE_LICENCE,
            _ => INSTALL_SOURCE_FIRMWARE_FIRST + i as u64,
        };
        if mk_install_source_size(kind).is_none() {
            return FirmwareSlot::Absent;
        }
        match read_raw(kind) {
            Ok(data) => FirmwareSlot::Read(Vec::leak(data)),
            Err(errno) => FirmwareSlot::Unread(errno),
        }
    });
    let (files, lines) = firmware_to_carry(&slots);
    for line in lines {
        say_line(&line);
    }
    Vec::leak(files)
}

fn read_all(kind: u64) -> Result<Vec<u8>, String> {
    read_raw(kind).map_err(|n| alloc::format!("the kernel refused the image (errno {n})"))
}

/// Sized once from the kernel's answer: a vector that doubles as it grows
/// would hold the image twice over at the last step.
fn read_raw(kind: u64) -> Result<Vec<u8>, i64> {
    let size = mk_install_source_size(kind).unwrap_or(0) as usize;
    let mut out: Vec<u8> = Vec::with_capacity(size);
    let mut buf = alloc::vec![0u8; CHUNK];
    loop {
        let n = mk_install_source(kind, out.len() as u64, &mut buf);
        if n < 0 {
            return Err(n);
        }
        if n == 0 {
            return Ok(out);
        }
        out.extend_from_slice(&buf[..n as usize]);
    }
}
