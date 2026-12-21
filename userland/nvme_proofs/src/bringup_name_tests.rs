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

//! What a failure is named by: the status fields of a failed command, an
//! unread health log, the field that refused a namespace, and a console line
//! that never overruns.

use crate::admin::{Completion, ControllerIdentity, NamespaceIdentity, SmartHealth};
use crate::line::{Line, LINE_BYTES};
use crate::nvm::{NamespaceGeometry, Refusal};

#[test]
fn a_failed_command_is_named_by_its_status_fields() {
    let c = |status: u16| Completion { dw0: 0, dw1: 0, sq_head: 0, sq_id: 0, cid: 1, status };
    // Invalid Field in Command (generic, 02h), phase set, DNR set.
    let e = c((0x02 << 1) | 1 | 0x8000);
    assert_eq!((e.status_code_type(), e.status_code(), e.do_not_retry()), (0, 0x02, true));
    assert!(!e.successful());
    // Invalid Queue Identifier (command specific, 01h).
    let e = c((1 << 9) | (0x01 << 1));
    assert_eq!((e.status_code_type(), e.status_code(), e.do_not_retry()), (1, 0x01, false));
    // Unrecovered Read Error (media, 81h).
    let e = c((2 << 9) | (0x81 << 1));
    assert_eq!((e.status_code_type(), e.status_code()), (2, 0x81));
    assert_eq!(c(1).status_code(), 0);
    assert!(c(1).successful());
}

#[test]
fn an_unread_health_log_is_all_zero() {
    let parsed = SmartHealth::parse(&[0u8; 512]);
    let unread = SmartHealth::unread();
    assert_eq!(unread.critical_warning, parsed.critical_warning);
    assert_eq!(unread.temperature_kelvin, 0);
    assert_eq!(unread.data_units_written, parsed.data_units_written);
    assert_eq!(unread.media_errors, 0);
    assert_eq!(unread.critical_temp_time, parsed.critical_temp_time);
}

#[test]
fn a_refused_namespace_says_which_field_refused_it() {
    let ctrl = |mdts: u8| {
        let mut p = [0u8; 4096];
        p[0x4d] = mdts;
        ControllerIdentity::parse(&p)
    };
    let ns = |nsze: u64, nlbaf: u8, flbas: u8, ms: u16, lbads: u8| {
        let mut p = [0u8; 4096];
        p[0..8].copy_from_slice(&nsze.to_le_bytes());
        p[0x19] = nlbaf;
        p[0x1a] = flbas;
        let slot = 0x80 + (flbas as usize & 0xf) * 4;
        p[slot..slot + 2].copy_from_slice(&ms.to_le_bytes());
        p[slot + 2] = lbads;
        NamespaceIdentity::parse(1, &p)
    };
    let check = |n: &NamespaceIdentity| NamespaceGeometry::check(&ctrl(0), n).err();
    assert_eq!(
        NamespaceGeometry::check(&ctrl(0), &NamespaceIdentity::absent()).err(),
        Some(Refusal::NoNamespace)
    );
    assert_eq!(check(&ns(0, 0, 0, 0, 12)), Some(Refusal::Empty));
    assert_eq!(check(&ns(8, 0, 0, 0, 10)), Some(Refusal::BlockSize(1024)));
    assert_eq!(check(&ns(8, 0, 0, 8, 12)), Some(Refusal::Metadata(8)));
    assert_eq!(check(&ns(8, 1, 2, 0, 12)), Some(Refusal::Format { index: 2, upper: 0, nlbaf: 1 }));
    assert_eq!(
        check(&ns(8, 3, 0x21, 0, 12)),
        Some(Refusal::Format { index: 1, upper: 1, nlbaf: 3 })
    );
    assert_eq!(check(&ns(8, 0, 0, 0, 12)), None);
    assert_eq!(check(&ns(8, 0, 0, 0, 9)), None);
}

#[test]
fn a_console_line_reads_as_written_and_never_overruns() {
    let mut l = Line::new();
    l.text(b"controller ")
        .hex_digits(0x8086, 4)
        .text(b":")
        .hex_digits(0x2522, 4)
        .text(b" sc ")
        .hex(0x02, 2)
        .text(b" n ")
        .dec(0)
        .text(b" ")
        .dec(u64::MAX);
    assert_eq!(
        l.finish(),
        b"nvme: controller 8086:2522 sc 0x02 n 0 18446744073709551615\n".as_slice()
    );
    let mut long = Line::new();
    for _ in 0..100 {
        long.text(b"0123456789").hex(u64::MAX, 16).dec(12345);
    }
    let out = long.finish();
    assert_eq!(out.len(), LINE_BYTES);
    assert_eq!(*out.last().unwrap(), b'\n');
    let mut wide = Line::new();
    assert_eq!(wide.hex(0xabc, 40).finish(), b"nvme: 0x0000000000000abc\n".as_slice());
}
