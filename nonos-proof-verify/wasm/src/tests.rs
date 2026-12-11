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

//! Exercise the browser file and command interface.

use super::*;

fn give(name: &str, data: &[u8]) {
    // SAFETY: both slices are live for the call.
    assert_eq!(unsafe { npv_file(name.as_ptr(), name.len(), data.as_ptr(), data.len()) }, 0);
}

fn fx(n: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../tests/fixture/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn argv(a: &str) -> i32 {
    // SAFETY: the slice is live for the call.
    unsafe { npv_run(a.as_ptr(), a.len()) }
}

fn stdout() -> String {
    // SAFETY: a null buffer asks the length; then `buf` has that room.
    let n = unsafe { npv_stdout(core::ptr::null_mut(), 0) };
    let mut buf = vec![0u8; n];
    // SAFETY: buf has room for n output bytes.
    unsafe { npv_stdout(buf.as_mut_ptr(), n) };
    String::from_utf8(buf).unwrap()
}

/// One test, as each instance has one state.
#[test]
fn the_page_answers_as_the_command_does() {
    npv_reset();
    give("caps_root.bin", &fx("caps_root.bin"));
    give("a.elf", &fx("a.elf"));
    give("a.trailer", &fx("a.trailer"));
    let ok = [
        "capsule",
        "--root",
        "caps_root.bin",
        "--image",
        "a.elf",
        "--caps",
        "0x18",
        "a.trailer",
        "--json",
    ]
    .join("\0");
    let ok = ok.as_str();
    assert_eq!(argv(ok), 0);
    assert!(stdout().contains("\"verdict\":\"verified\""), "{}", stdout());
    // A changed capability bit fails; a file never handed over cannot be checked.
    assert_eq!(argv(&ok.replace("0x18", "0x19")), 1);
    assert_eq!(argv(&ok.replace("a.trailer", "b.trailer")), 2);
    assert!(stdout().contains("cannot read b.trailer: not found"));
    let mut flipped = fx("a.trailer");
    *flipped.last_mut().expect("nonempty trailer fixture") ^= 1;
    give("a.trailer", &flipped);
    assert_eq!(argv(ok), 1);
    assert_eq!(argv(""), 2);
    assert_eq!(argv("--help"), 0);
    npv_reset();
    assert_eq!(argv(ok), 2);
}
