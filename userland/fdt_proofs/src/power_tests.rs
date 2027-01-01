// NONOS Operating System (AGPL-3.0-or-later)
//! The power domains of an Apple machine, read whole or not at all.

use crate::arch::fdt::find::power::{find, Domain, Power, MAX_DOMAINS};
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

/// A domain: its device, its name and its `reg`.
type Node<'a> = (Option<&'a str>, Option<&'a str>, Option<[u32; 2]>);

fn read(domains: &[Node]) -> Result<Power, FdtError> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    for (i, (device, name, reg)) in domains.iter().enumerate() {
        b = b.begin(&format!("power-state@{i}"));
        b = b.prop("compatible", &text("nonos,power-state"));
        for (prop, value) in [("label", device), ("nonos,domain", name)] {
            b = if let Some(v) = value { b.prop(prop, &text(v)) } else { b };
        }
        b = if let Some(reg) = reg { b.prop("reg", &cells(reg)) } else { b }.end();
    }
    let blob = b.end().token(END).finish();
    find(&Fdt::from_bytes(&blob).unwrap())
}

fn padded(s: &str) -> [u8; 16] {
    let mut out = [0; 16];
    out[..s.len()].copy_from_slice(s.as_bytes());
    out
}

const USB: Node = (Some("usb-drd0"), Some("SIXTEEN_LETTERS_"), Some([0x100, 4]));

#[test]
fn a_register_is_kept_and_a_device_without_one_keeps_its_reason() {
    let p = read(&[USB, (Some("mtp"), Some("not in the tree"), None)]).unwrap();
    let domain = |d, n, reg| Domain { device: padded(d), name: padded(n), reg };
    assert_eq!(p.count, 2);
    assert_eq!(
        p.domains[..2],
        [
            domain("usb-drd0", "SIXTEEN_LETTERS_", Some(0x100)),
            domain("mtp", "not in the tree", None)
        ]
    );
    assert_eq!(read(&[]), Ok(Power::NONE), "a tree without any");
}

#[test]
fn one_domain_out_of_form_refuses_them_all() {
    for (why, bad) in [
        ("no device", (None, USB.1, USB.2)),
        ("no name", (USB.0, None, USB.2)),
        ("name too long", (USB.0, Some("SEVENTEEN_LETTERS"), USB.2)),
        ("name that moves the line", (USB.0, Some("A\nB"), USB.2)),
        ("register off a word", (USB.0, USB.1, Some([0x112, 4]))),
        ("register too short", (USB.0, USB.1, Some([0x110, 3]))),
    ] {
        assert_eq!(read(&[USB, bad]), Err(FdtError::BadCells), "{why}");
    }
}

#[test]
fn as_many_domains_as_there_is_room_for_and_no_more() {
    let all = [USB; MAX_DOMAINS + 1];
    assert_eq!(read(&all[1..]).unwrap().count, MAX_DOMAINS);
    assert_eq!(read(&all), Err(FdtError::BadCells));
}
