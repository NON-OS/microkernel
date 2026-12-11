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

//! A line that names something personal is dropped whole.

use crate::scrub_run::run;

#[test]
fn a_line_that_names_something_personal_is_dropped_whole() {
    for line in [
        "[WIFI] joined SSID HomeNet",
        "ssid=\"cafe\"",
        "[NVME] serial S4EWNX0R123456",
        "SN: PF2ABCDE",
        "s/n 12345",
        "[GPT] disk UUID follows",
        "Ethernet MAC=00",
        "[USB] passphrase set",
        "Password: x",
        "open /home/user/notes",
        "hostname box",
        "username root",
        "guid 1",
        "PSK cached",
        "hwaddr is",
        "wwn 5000",
        "-----BEGIN CERTIFICATE-----",
        "[TPM] EK cert read",
        "aik loaded",
        "ekpub follows",
        "certificate chain",
    ] {
        assert_eq!(run(line), None, "{line}");
    }
}

#[test]
fn a_line_of_binary_is_dropped_whole() {
    let mut der = vec![0x30, 0x82, 0x01, 0x0a];
    der.extend((0u8..=255).step_by(7));
    let quote = [&[0xffu8, b'T', b'C', b'G', 0x80, 0x18][..], &[0x00; 6], b"abc"].concat();
    for line in [der, quote, b"\x01\x02\x03\x04\x05\x06\x07\x08".to_vec()] {
        assert_eq!(crate::scrub_run::run_bytes(&line), None, "{line:?}");
    }
}
