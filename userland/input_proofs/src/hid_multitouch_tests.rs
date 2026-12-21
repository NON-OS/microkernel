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

//! A full-size multi-contact precision-touchpad report: its contact count, past
//! the sixty-fourth byte, decodes with the rest of the report.

use crate::hid::{decode_touch, parse};

// A multi-contact precision-touchpad report: the same tip/X/Y head, then a
// reserved block standing in for four more finger slots, then the contact
// count and clickpad button. The reserved block pushes the contact count past
// the sixty-fourth byte, which is exactly the region the input read used to
// truncate, so this pins that a full-size report now decodes end to end.
const MULTI_CONTACT_DESC: &[u8] = &[
    0x05, 0x0D, // Usage Page (Digitizer)
    0x09, 0x05, // Usage (Touch Pad)
    0xA1, 0x01, // Collection (Application)
    0x85, 0x01, //   Report ID (1)
    0x09, 0x22, //   Usage (Finger)
    0xA1, 0x02, //   Collection (Logical)
    0x05, 0x0D, //     Usage Page (Digitizer)
    0x09, 0x42, //     Usage (Tip Switch)
    0x25, 0x01, //     Logical Maximum (1)
    0x75, 0x01, //     Report Size (1)
    0x95, 0x01, //     Report Count (1)
    0x81, 0x02, //     Input (Data,Var,Abs)
    0x95, 0x07, //     Report Count (7)
    0x81, 0x03, //     Input (Const)  padding to a byte
    0x05, 0x01, //     Usage Page (Generic Desktop)
    0x26, 0xFF, 0x0F, // Logical Maximum (4095)
    0x75, 0x10, //     Report Size (16)
    0x95, 0x01, //     Report Count (1)
    0x09, 0x30, //     Usage (X)
    0x81, 0x02, //     Input
    0x09, 0x31, //     Usage (Y)
    0x81, 0x02, //     Input
    0xC0, //   End Collection
    0x75, 0x08, //   Report Size (8)
    0x95, 0x3C, //   Report Count (60)   reserved: four more finger slots
    0x81, 0x03, //   Input (Const)  480 bits, offset 40..520
    0x05, 0x0D, //   Usage Page (Digitizer)
    0x09, 0x54, //   Usage (Contact Count)
    0x25, 0x7F, //   Logical Maximum (127)
    0x75, 0x08, //   Report Size (8)
    0x95, 0x01, //   Report Count (1)
    0x81, 0x02, //   Input                contact count at bit 520 (byte 65)
    0x05, 0x09, //   Usage Page (Button)
    0x09, 0x01, //   Usage (Button 1)
    0x25, 0x01, //   Logical Maximum (1)
    0x75, 0x01, //   Report Size (1)
    0x95, 0x01, //   Report Count (1)
    0x81, 0x02, //   Input                button at bit 528
    0x95, 0x07, //   Report Count (7)
    0x81, 0x03, //   Input (Const)  padding
    0xC0, // End Collection
];

#[test]
fn contact_count_field_sits_past_the_old_read_cap() {
    let layout = parse(MULTI_CONTACT_DESC);
    assert!(layout.is_absolute_touch());
    // The contact count lands at byte 65 of the report body, past the 64-byte
    // window the input read used to clamp to. Guard the offset so a descriptor
    // change that quietly moves it back inside 64 bytes trips this test.
    assert!(layout.contact_count.bit_offset >= 512, "contact count must be past byte 64");
    assert_eq!(layout.contact_count.bit_offset, 520);
    assert_eq!(layout.button.bit_offset, 528);
}

#[test]
fn decodes_full_size_multi_contact_report() {
    let layout = parse(MULTI_CONTACT_DESC);
    // A 68-byte report (one report-id byte, a 67-byte body). Everything up to
    // byte 5 is the primary contact; bytes 5..65 are the reserved finger slots;
    // byte 65 is the contact count; byte 66 carries the button.
    let mut report = [0u8; 68];
    report[0] = 0x01; // report id
    report[1] = 0x01; // tip = 1
    report[2..4].copy_from_slice(&1000u16.to_le_bytes()); // X = 1000
    report[4..6].copy_from_slice(&500u16.to_le_bytes()); // Y = 500
    report[66] = 0x03; // contact count = 3 (body byte 65)
    report[67] = 0x01; // button = 1 (body byte 66)
    let s = decode_touch(&report, &layout).unwrap();
    assert!(s.tip);
    assert_eq!(s.x, 1000);
    assert_eq!(s.y, 500);
    assert_eq!(s.contacts, 3, "three-finger count read from past byte 64");
    assert!(s.button, "clickpad button read from past byte 64");
    /*
     * The same report cut at the old 64-byte cap ends before the contact count
     * and the button. The decoder drops it whole rather than read zeros there,
     * so a short read can neither lose a finger nor release a held button.
     */
    assert!(decode_touch(&report[..64], &layout).is_none());
}
