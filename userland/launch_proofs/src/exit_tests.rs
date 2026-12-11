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

//! The stamps of the exit line, read back as tools/nonos_records/parse.py reads
//! them: the status, and the clock at spawn and at exit in nanoseconds.

use crate::launch_trace::line::{render, stamps, Text, LINE_MAX};
use crate::launch_trace::phase::Phase;
use crate::launch_trace::record::{Record, NAME_MAX, ORDER};

fn exit_line(r: &Record, status: Option<i32>, exit_ns: u64) -> String {
    let mut t = Text::new();
    render(r, b"exit", &mut t);
    stamps(r, status, exit_ns, &mut t);
    String::from_utf8(t.as_bytes().to_vec()).unwrap()
}

#[test]
fn a_tool_run_ends_with_its_status_and_both_stamps() {
    let mut r = Record::begin(b"app.linux.term", 5_000_000);
    r.set_pid(41);
    r.mark(Phase::CertVerified, 5_400_000);
    r.mark(Phase::FirstSyscall, 6_000_000);
    assert_eq!(
        exit_line(&r, Some(0), 9_250_000),
        "[LAUNCH] app.linux.term pid=41 cert=400 manifest=- attest=- create=- elf=- \
         install=- queue=- syscall=600 surface=- frame=- total=1000 end=exit \
         status=0 spawn_ns=5000000 exit_ns=9250000"
    );
}

#[test]
fn a_kill_has_no_status_and_a_negative_one_keeps_its_sign() {
    let r = Record::begin(b"x", 7);
    assert!(exit_line(&r, None, 9).ends_with(" status=- spawn_ns=7 exit_ns=9"));
    assert!(exit_line(&r, Some(-3), 9).ends_with(" status=-3 spawn_ns=7 exit_ns=9"));
    let min = exit_line(&r, Some(i32::MIN), 9);
    assert!(min.contains(" status=-2147483648 "), "{min}");
}

#[test]
fn the_longest_exit_line_fits_the_buffer() {
    let mut r = Record::begin(&[b'z'; NAME_MAX], 0);
    r.set_pid(u32::MAX);
    for (i, p) in ORDER.iter().enumerate().skip(1) {
        r.mark(*p, if i == ORDER.len() - 1 { u64::MAX } else { (i as u64) * (u64::MAX / 11) });
    }
    let text = exit_line(&r, Some(i32::MIN), u64::MAX);
    assert!(text.len() < LINE_MAX, "{} bytes", text.len());
    assert!(text.ends_with(&format!(" exit_ns={}", u64::MAX)));
}
