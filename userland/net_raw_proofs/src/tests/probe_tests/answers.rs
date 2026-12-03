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

//! What lab.probe hears back, read.

use super::{answer, HOST, ME};
use crate::lab::parse as lab;
use crate::probe::{seen, Seen, SOURCE_PORT};
use nonos_raw_packet::tcp;

#[test]
fn an_answer_reads_as_open_closed_or_not_ours() {
    let c = lab(Some("10.9.0.15"), Some("10.9.0.0/24")).unwrap();
    let nets: Vec<_> = c.nets().collect();
    let read = |f: &[u8]| seen(f, ME, HOST, &nets);
    assert_eq!(read(&answer(HOST, ME, 9000, SOURCE_PORT, tcp::SYN | tcp::ACK)), Seen::Open(9000));
    assert_eq!(read(&answer(HOST, ME, 22, SOURCE_PORT, tcp::RST | tcp::ACK)), Seen::Closed(22));
    assert_eq!(read(&answer(HOST, ME, 22, 41_000, tcp::RST)), Seen::Other, "another conversation");
    assert_eq!(
        read(&answer([10, 9, 0, 3], ME, 22, SOURCE_PORT, tcp::RST)),
        Seen::Other,
        "another host"
    );
    assert_eq!(
        read(&answer([10, 0, 2, 2], [10, 0, 2, 15], 80, 5000, tcp::ACK)),
        Seen::Foreign,
        "the uplink's"
    );
    assert_eq!(read(&answer(HOST, [8, 8, 8, 8], 80, 5000, tcp::ACK)), Seen::Foreign);
    assert_eq!(read(&[0u8; 20]), Seen::Other);
}
