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

/*
 * A name run into the next word is still the name: a capital before a small
 * letter starts the next word, and the long names of a unit identity match
 * at the start of any word. A short serial is dropped with its line, so its
 * length does not matter.
 */
#[test]
fn a_name_joined_to_the_next_word_is_dropped_whole() {
    for line in [
        "SerialNumber: PF2ABCDE",
        "Serial_Number AB12",
        "serialnumber AB12",
        "DiskSerialNumber X9",
        "MACAddress 0",
        "macaddress 0",
        "UUIDValue 1",
        "uuidvalue 1",
        "HostName box",
        "SN: A1",
        "[NVME] sn=Z",
    ] {
        assert_eq!(run(line), None, "{line}");
    }
}

/*
 * Words that only begin with the letters of a short name are kept: a capital
 * run ("MACHINE", "SNMP") is no joined name, and neither is a small letter
 * after the name ("machine", "snapshot"). "serialize" begins with "serial"
 * and is dropped, as every word starting with a long identity name is.
 */
#[test]
fn ordinary_words_are_kept_and_long_name_starts_are_not() {
    for line in ["[ACPI] MACHINE CHECK off", "machine ok", "snapshot taken", "SNMP off"] {
        assert!(run(line).is_some(), "{line}");
    }
    assert_eq!(run("serialize done"), None);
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
