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

//! The radio switch read from firmware written as laptops write it: a Dell
//! radio button device's CRBT and GRBT, a ThinkPad hotkey device's WLSW,
//! found by _HID or _CID, string or EISA id; an absent device passed over;
//! the first source in the namespace answering; and a method absent, or
//! answering out of shape, read as no reading.

use crate::consts::at;
use crate::enc::*;
use crate::platform::{eisa_id, inventory};
use crate::probe::Probe;
use crate::radio_switch::*;
use crate::run::boot;
use crate::tests::platform::run::evaluator;

/// The EISA integer whose text is `id`, as firmware stores one.
fn eisa(id: &str) -> u64 {
    let b = id.as_bytes();
    let letters = b[..3].iter().fold(0u32, |a, c| (a << 5) | u32::from(c - 0x40));
    let hex = u32::from_str_radix(&id[3..], 16).unwrap();
    let v = ((letters << 16) | hex).swap_bytes();
    assert_eq!(&eisa_id(v), b, "the encoding round trips");
    u64::from(v)
}

fn dell(path: &str, hid: &str, sta: u64, crbt: &[u8], grbt: &[u8]) -> Vec<u8> {
    let body = cat(&[&name_obj("_HID", &string(hid)), &name_obj("_STA", &int(sta)), crbt, grbt]);
    device(path, &body)
}

fn thinkpad(path: &str, ids: &[u8], wlsw: &[u8]) -> Vec<u8> {
    device(path, &cat(&[ids, wlsw]))
}

fn found(machine: &[u8]) -> (crate::load::Aml, Option<(Source, crate::namespace::Id)>) {
    let (mut aml, _) = boot(machine, 2);
    let mut probe = Probe::default();
    let (devices, _) = inventory(&mut aml, &mut evaluator(&mut probe));
    let dev = radio_switch_device(&devices);
    (aml, dev)
}

fn reading(machine: &[u8]) -> Option<Reading> {
    let (mut aml, dev) = found(machine);
    let (source, dev) = dev?;
    read(&mut aml, &mut evaluator(&mut Probe::default()), source, dev)
}

#[test]
fn a_dell_radio_button_answers_crbt_and_grbt_and_an_absent_one_is_passed_over() {
    let m = cat(&[
        &dell("\\_SB.RBT0", "DELRBTN", 0, &method("CRBT", 0, &ret(&int(9))), &[]),
        &dell(
            "\\_SB.RBTN",
            "DELLABCE",
            0x0F,
            &method("CRBT", 0, &ret(&int(1))),
            &method("GRBT", 0, &ret(&int(0))),
        ),
    ]);
    let (aml, dev) = found(&m);
    assert_eq!(dev, Some((Source::Dell, at(&aml, "\\_SB.RBTN").unwrap())));
    assert_eq!(reading(&m), Some(Reading::Dell { kind: 1, state: 0 }));
}

#[test]
fn a_thinkpad_hotkey_device_answers_wlsw_by_eisa_hid_or_cid() {
    let by_hid = name_obj("_HID", &int(eisa("IBM0068")));
    let wlsw = method("WLSW", 0, &ret(&name("\\WSWV")));
    let m = cat(&[&name_obj("\\WSWV", &int(1)), &thinkpad("\\_SB.HKEY", &by_hid, &wlsw)]);
    assert_eq!(found(&m).1.map(|f| f.0), Some(Source::ThinkPad));
    assert_eq!(reading(&m), Some(Reading::ThinkPad { switch: 1 }));
    let by_cid =
        cat(&[&name_obj("_HID", &string("VEN0001")), &name_obj("_CID", &int(eisa("LEN0068")))]);
    let m = thinkpad("\\_SB.HKEY", &by_cid, &method("WLSW", 0, &ret(&int(0))));
    assert_eq!(reading(&m), Some(Reading::ThinkPad { switch: 0 }));
}

#[test]
fn the_first_source_found_answers() {
    let tp = thinkpad(
        "\\_SB.HKEY",
        &name_obj("_HID", &string("LEN0068")),
        &method("WLSW", 0, &ret(&int(1))),
    );
    let dl = dell(
        "\\_SB.RBTN",
        "DELRBTN",
        0x0F,
        &method("CRBT", 0, &ret(&int(2))),
        &method("GRBT", 0, &ret(&int(1))),
    );
    assert_eq!(reading(&cat(&[&tp, &dl])), Some(Reading::ThinkPad { switch: 1 }));
    assert_eq!(reading(&cat(&[&dl, &tp])), Some(Reading::Dell { kind: 2, state: 1 }));
}

#[test]
fn a_method_absent_or_out_of_shape_is_no_reading() {
    let no_grbt = dell("\\_SB.RBTN", "DELRBTN", 0x0F, &method("CRBT", 0, &ret(&int(0))), &[]);
    let (_, dev) = found(&no_grbt);
    assert_eq!(dev.map(|d| d.0), Some(Source::Dell), "the device is found");
    assert_eq!(reading(&no_grbt), None, "but it does not answer");
    let text = thinkpad(
        "\\_SB.HKEY",
        &name_obj("_HID", &string("LEN0068")),
        &method("WLSW", 0, &ret(&string("on"))),
    );
    assert_eq!(reading(&text), None);
    let none = device("\\_SB.OTHR", &name_obj("_HID", &string("PNP0C0D")));
    assert_eq!(found(&none).1, None);
}

#[test]
fn the_body_carries_the_kind_then_the_raw_integers() {
    let d = Reading::Dell { kind: 3, state: 0x1_0000_0001 }.body();
    assert_eq!(d[0], 1);
    assert_eq!(&d[1..8], &[0; 7]);
    assert_eq!(u64::from_le_bytes(d[8..16].try_into().unwrap()), 3);
    assert_eq!(u64::from_le_bytes(d[16..24].try_into().unwrap()), 0x1_0000_0001);
    let t = Reading::ThinkPad { switch: u64::MAX }.body();
    assert_eq!((t[0], &t[1..8]), (2, &[0u8; 7][..]));
    assert_eq!(u64::from_le_bytes(t[8..16].try_into().unwrap()), u64::MAX);
    assert_eq!(&t[16..24], &[0; 8]);
}

#[test]
fn every_thinkpad_hotkey_id_answers_by_hid_text_or_eisa() {
    for id in ["IBM0068", "LEN0068", "LEN0268"] {
        for hid in [string(id), int(eisa(id))] {
            let m =
                thinkpad("\\_SB.HKEY", &name_obj("_HID", &hid), &method("WLSW", 0, &ret(&int(1))));
            assert_eq!(reading(&m), Some(Reading::ThinkPad { switch: 1 }), "{id}");
        }
    }
    let near = thinkpad(
        "\\_SB.HKEY",
        &name_obj("_HID", &string("LEN0168")),
        &method("WLSW", 0, &ret(&int(1))),
    );
    assert_eq!(found(&near).1, None, "an id the drivers do not list");
}
