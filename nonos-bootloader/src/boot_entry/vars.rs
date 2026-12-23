// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The firmware variables the entry of the loader is made of: Boot#### and
//! BootOrder under the global vendor, and the record of the loader that it
//! placed its entry, under the NØNOS vendor GUID. The record is
//! non-volatile and boot-service only, so nothing after ExitBootServices
//! reads or writes it. The No DMA protection setting of the boot menu is kept the
//! same way, for the same reason: no running system can grant it to
//! itself.

use alloc::vec;
use alloc::vec::Vec;
use uefi::table::runtime::{RuntimeServices, VariableAttributes, VariableVendor};
use uefi::{cstr16, guid, CStr16};

use super::boot_order::{boot_name, boot_number};
use super::kept::{self, Variable};

/// The NØNOS vendor GUID for variables the loader owns.
pub const NONOS_VENDOR: VariableVendor =
    VariableVendor(guid!("ea3b3eff-4fef-4681-b175-ae6369ed35fb"));

/// The record (record.rs): the option number and the path it boots.
const RECORD: &CStr16 = cstr16!("NonosBootEntry");
const BOOT_ORDER: &CStr16 = cstr16!("BootOrder");
/// The No DMA protection setting: one byte, 1 allowed. Anything else, an absent
/// variable among it, is not allowed.
const DMA_CONSENT: &CStr16 = cstr16!("NonosDmaConsent");

/// Boot#### and BootOrder as the specification sets them (UEFI 2.10, 3.3).
fn global_attributes() -> VariableAttributes {
    VariableAttributes::NON_VOLATILE
        | VariableAttributes::BOOTSERVICE_ACCESS
        | VariableAttributes::RUNTIME_ACCESS
}

/// A variable of the loader in this firmware.
pub struct Own<'a>(pub &'a RuntimeServices, pub &'a CStr16);

impl Variable for Own<'_> {
    fn get(&self) -> Option<(Vec<u8>, u32)> {
        get(self.0, self.1, &NONOS_VENDOR).map(|(value, a)| (value, a.bits()))
    }

    fn delete(&mut self) -> bool {
        self.0.delete_variable(self.1, &NONOS_VENDOR).is_ok()
    }

    fn set(&mut self, value: &[u8]) -> bool {
        let attributes = VariableAttributes::from_bits_retain(kept::KEPT);
        self.0.set_variable(self.1, &NONOS_VENDOR, attributes, value).is_ok()
    }
}

/// The value the loader kept under `name`, and nothing another system left
/// there (kept.rs).
pub(super) fn kept(rt: &RuntimeServices, name: &CStr16) -> Option<Vec<u8>> {
    kept::taken(&Own(rt, name))
}

/// Keep `value` under `name`; false when the firmware did not.
pub(super) fn keep(rt: &RuntimeServices, name: &CStr16, value: &[u8]) -> bool {
    kept::keep(&mut Own(rt, name), value)
}

/// The value of a variable, `None` when it is absent or cannot be read.
fn read(rt: &RuntimeServices, name: &CStr16, vendor: &VariableVendor) -> Option<Vec<u8>> {
    get(rt, name, vendor).map(|(value, _)| value)
}

fn get(
    rt: &RuntimeServices,
    name: &CStr16,
    vendor: &VariableVendor,
) -> Option<(Vec<u8>, VariableAttributes)> {
    let size = rt.get_variable_size(name, vendor).ok()?;
    let mut buf = vec![0u8; size];
    let (value, attributes) = rt.get_variable(name, vendor, &mut buf).ok()?;
    let len = value.len();
    buf.truncate(len);
    Some((buf, attributes))
}

pub fn record(rt: &RuntimeServices) -> Option<Vec<u8>> {
    kept(rt, RECORD)
}

pub fn write_record(rt: &RuntimeServices, record: &[u8]) -> bool {
    keep(rt, RECORD, record)
}

/// A development emulation build (dev-qemu) gives the consent itself: it
/// runs in a virtual machine the developer configured, where no person sits
/// at a boot menu. Every other loader, standard-qemu included, carries
/// nonos-release and takes the consent from the boot menu alone
/// (NKA-2026-030).
pub const EMULATION_CONSENT: bool = cfg!(feature = "dev-qemu");

/// Whether the person allowed devices full memory access on a machine with
/// no IOMMU in service. Only the exact value [1] counts, and only as the loader
/// kept it.
pub fn dma_consent(rt: &RuntimeServices) -> bool {
    EMULATION_CONSENT || kept(rt, DMA_CONSENT).as_deref() == Some(&[1u8][..])
}

/// Keep the setting. Non-volatile and boot-service only, as the record is.
pub fn write_dma_consent(rt: &RuntimeServices, allowed: bool) -> bool {
    keep(rt, DMA_CONSENT, &[allowed as u8])
}

/// Every Boot#### number that exists under the global vendor.
pub fn boot_numbers(rt: &RuntimeServices) -> Vec<u16> {
    let Ok(keys) = rt.variable_keys() else {
        return Vec::new();
    };
    keys.iter()
        .filter(|key| key.vendor == VariableVendor::GLOBAL_VARIABLE)
        .filter_map(|key| key.name().ok().and_then(|name| boot_number(name.to_u16_slice())))
        .collect()
}

pub fn boot_option(rt: &RuntimeServices, number: u16) -> Option<Vec<u8>> {
    let name = boot_name(number);
    read(rt, CStr16::from_u16_with_nul(&name).ok()?, &VariableVendor::GLOBAL_VARIABLE)
}

pub fn write_boot_option(rt: &RuntimeServices, number: u16, option: &[u8]) -> bool {
    let name = boot_name(number);
    let Ok(name) = CStr16::from_u16_with_nul(&name) else {
        return false;
    };
    rt.set_variable(name, &VariableVendor::GLOBAL_VARIABLE, global_attributes(), option).is_ok()
}

/// The value of BootOrder; an absent BootOrder is an empty one.
pub fn boot_order(rt: &RuntimeServices) -> Vec<u8> {
    read(rt, BOOT_ORDER, &VariableVendor::GLOBAL_VARIABLE).unwrap_or_default()
}

pub fn write_boot_order(rt: &RuntimeServices, order: &[u8]) -> bool {
    rt.set_variable(BOOT_ORDER, &VariableVendor::GLOBAL_VARIABLE, global_attributes(), order)
        .is_ok()
}
