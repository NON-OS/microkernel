// NONOS Operating System (AGPL-3.0-or-later)
//! The power domains behind a device, read from a `devices` table in each of
//! the forms m1n1 reads (short or long ids, `ps-regs` or `ps-groups`) and
//! written into the tree of the kernel.

use super::adt_power_tree::*;
use super::kernel_tree_tests::PLAN;
use crate::adt::Adt;
use crate::adt_power::*;
use crate::arch::fdt::find::power::find as kernel_power;
use crate::arch::fdt::parser::Fdt;
use crate::{kernel_tree, machine};

const BUS: u64 = SECOND + 0x4000 + 32;
const OWN: u64 = SECOND + 0x4000 + 40;
const ROOT: u64 = FIRST + 0x100 + 8;

#[test]
fn every_form_of_the_table_gives_the_same_registers() {
    for (short, blocks) in
        [(true, "ps-regs"), (false, "ps-regs"), (true, "ps-groups"), (false, "ps-groups")]
    {
        let p = read(&tree(devices(&ALL, short), blocks, &[0x22], &[0x21, 0x22]));
        let why = format!("short {short}, {blocks}");
        assert_eq!(regs(&p[USB]), Ok(vec![OWN, BUS, ROOT]), "{why}: the group has none");
        assert_eq!(regs(&p[PCIE]), Ok(vec![BUS, OWN, ROOT]), "{why}: each once");
        let others: Vec<_> = (0..DEVICES.len()).filter(|i| ![USB, PCIE].contains(i)).collect();
        assert!(others.iter().all(|i| p[*i] == Err(PowerError::Absent)), "{why}: no gate, no node");
    }
}

#[test]
fn a_device_behind_a_group_alone_is_not_in_the_tree() {
    let mut all = ALL;
    all[1].2 = [0, 0];
    let p = read(&tree(devices(&all, false), "ps-groups", &[9], &[0x22]));
    assert_eq!(regs(&p[USB]), Err(PowerError::Absent));
    assert!(p[PCIE].is_ok());
}

#[test]
fn a_ring_of_parents_ends() {
    let mut all = ALL;
    all[0].2 = [0x22, 0];
    let p = read(&tree(devices(&all, false), "ps-regs", &[0x22], &[7]));
    assert_eq!(regs(&p[USB]), Ok(vec![OWN, BUS, ROOT]));
    assert_eq!(regs(&p[PCIE]), Ok(vec![ROOT, OWN, BUS]));
}

#[test]
fn the_kernel_reads_back_what_the_stage_wrote() {
    let blob = tree(devices(&ALL, true), "ps-regs", &[0x22], &[0x99]);
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let power = kernel_power(&Fdt::from_bytes(&out[..len]).unwrap()).unwrap();
    let text = |b: &[u8; 16]| String::from_utf8(b.to_vec()).unwrap().replace('\0', "");
    let got = power.domains[..power.count].iter().map(|d| (text(&d.device), text(&d.name), d.reg));
    let want = [
        ("mtp", "not in the tree", None),
        ("usb-drd0", "USB", Some(OWN)),
        ("usb-drd0", "USB_BUS", Some(BUS)),
        ("usb-drd0", "SBR", Some(ROOT)),
        ("atc-phy0", "not in the tree", None),
        ("usb-drd1", "not in the tree", None),
        ("atc-phy1", "not in the tree", None),
        ("apcie", "no such domain", None),
    ];
    let want = want.map(|(d, n, r)| (d.to_string(), n.to_string(), r));
    assert_eq!(got.collect::<Vec<_>>(), want);
}
