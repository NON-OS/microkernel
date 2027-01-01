// NONOS Operating System (AGPL-3.0-or-later)
//! The fixture with a table of power domains, in each form m1n1 reads.

use crate::adt::Adt;
use crate::adt_power::{find, Domains, Power, PowerError};
use crate::fixture::*;

/// The two windows of the power manager in the fixture, as the CPU sees them.
pub(crate) const FIRST: u64 = 0x3_8070_0000;
pub(crate) const SECOND: u64 = 0x3_8828_0000;

/// What one entry of `devices` says.
#[derive(Clone, Copy)]
pub(crate) struct Dev(pub u8, pub u16, pub [u16; 2], pub u8, pub u8, pub &'static str);

pub(crate) fn devices(all: &[Dev], short: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for Dev(flags, id, parents, index, block, name) in all {
        let mut e = [0u8; 48];
        e[0] = *flags;
        if short {
            (e[3], e[4], e[5]) = (*id as u8, parents[0] as u8, parents[1] as u8);
        } else {
            e[4..6].copy_from_slice(&parents[0].to_le_bytes());
            e[6..8].copy_from_slice(&parents[1].to_le_bytes());
            e[26..28].copy_from_slice(&id.to_le_bytes());
        }
        (e[10], e[11]) = (*index, *block);
        let at = ((u32::from(*block) << 24) | (u32::from(*index) * 8)).to_le_bytes();
        e[16..20].copy_from_slice(&at);
        e[32..32 + name.len()].copy_from_slice(name.as_bytes());
        out.extend(e);
    }
    out
}

/// A group with no register above the bus, which is above the device.
pub(crate) const ALL: [Dev; 5] = [
    Dev(0x08, 7, [0, 0], 1, 0, "SBR"),
    Dev(0x10, 9, [7, 0], 0xff, 0xff, "GROUP"),
    Dev(0x01, 0x21, [9, 7], 4, 1, "USB_BUS"),
    Dev(0x00, 0x22, [0x21, 0], 5, 1, "USB"),
    Dev(0x00, 0x23, [7, 0], 6, 0, "UNUSED"),
];

pub(crate) fn words(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}

pub(crate) fn gated(name: &str, gates: &[u32]) -> N {
    node(name, vec![("clock-gates", words(gates))], vec![])
}

/// The fixture with `table` in its power manager and the gates of its first
/// USB controller and of PCIe given. MTP names none, as on the M5.
pub(crate) fn tree(table: Vec<u8>, blocks: &'static str, usb: &[u32], pcie: &[u32]) -> Vec<u8> {
    let mut t = m5_tree();
    let io = at(&mut t, &["arm-io"]);
    io.children.extend([gated("mtp", &[]), gated("usb-drd0", usb), gated("apcie", pcie)]);
    let pmgr = at(&mut t, &["arm-io", "pmgr"]);
    set(pmgr, "devices", table);
    set(pmgr, blocks, words(&[0, 0x100, 0, 1, 0x4000, 0]));
    bytes(&t)
}

pub(crate) const USB: usize = 1;
pub(crate) const PCIE: usize = 5;

pub(crate) fn read(blob: &[u8]) -> Power {
    find(&Adt::new(blob).unwrap())
}

/// The registers of a device, in their order.
pub(crate) fn regs(d: &Result<Domains, PowerError>) -> Result<Vec<u64>, PowerError> {
    d.map(|all| all.iter().flatten().map(|d| d.reg).collect())
}
