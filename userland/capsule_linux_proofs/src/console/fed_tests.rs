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

//! The input of a box that a program started: the agent hands `python3 -` its
//! script and closes it. The script was never read, and python ended with no
//! word, since a family on no terminal was told its input had ended.

use super::queue::Queue;
use super::queue_piece::Taken;

const INPUT: &str = include_str!("../../../capsule_linux/src/linux/console/input.rs");
const READY: &str = include_str!("../../../capsule_linux/src/linux/console/input_ready.rs");
const TTY: &str = include_str!("../../../capsule_linux/src/linux/console/state/tty.rs");

fn all(q: &mut Queue) -> Vec<u8> {
    let mut out = Vec::new();
    while let Taken::Bytes(b) = q.take(4096) {
        out.extend(b);
    }
    out
}

#[test]
fn a_script_is_read_whole_and_then_ends() {
    let mut q = Queue::new();
    assert_eq!(q.take(16), Taken::Empty, "nothing yet is a wait, not an end");
    q.feed(b"import os\nprint(1)");
    q.feed(b"\n");
    q.close();
    assert_eq!(all(&mut q), b"import os\nprint(1)\n");
}

#[test]
fn a_closed_input_ends_at_every_read() {
    let mut q = Queue::new();
    q.close();
    q.close();
    assert_eq!(q.take(16), Taken::Eof);
    assert_eq!(q.take(16), Taken::Empty, "one end however often it was said");
    q.close();
    assert_eq!(q.take(16), Taken::Eof);
}

#[test]
fn a_byte_a_terminal_reads_as_the_end_is_a_byte() {
    let mut q = Queue::new();
    q.feed(&[0x04]);
    assert_eq!(q.queued(), 1);
    assert_eq!(q.take(16), Taken::Bytes(vec![0x04]));
}

#[test]
fn only_a_box_on_no_terminal_is_fed() {
    assert!(TTY.contains("crate::linux::box_only::ON && !attached()"));
    assert!(INPUT.contains("if len == 0 || !(attached() || fed()) {"));
    assert!(INPUT.contains("if fed && n == -errno::ENOENT {"));
    assert!(READY.contains("if !attached() && !fed() {"));
}
