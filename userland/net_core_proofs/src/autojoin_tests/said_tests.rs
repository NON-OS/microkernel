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

//! Autojoin's lines on the serial log, each written whole.
/*
 * A join that failed was said in three writes, and the kernel takes each as
 * a line: "saved Wi-Fi network not joined: " alone, the reason on a line of
 * its own without the tag, and an empty line. A person reading the log, or
 * a row waiting for the sentence, never saw it whole.
 */
#[test]
fn a_head_and_its_reason_are_one_line() {
    use crate::autojoin_said::{compose, LINE_MAX};
    let mut buf = [0u8; LINE_MAX];
    let line = compose(
        &mut buf,
        b"[NET-CORE] saved Wi-Fi network not joined: ",
        b"The handshake did not finish; check the passphrase",
    );
    assert_eq!(
        line,
        b"[NET-CORE] saved Wi-Fi network not joined: The handshake did not finish; check the passphrase\n"
    );
    let long = [b'x'; 400];
    let cut = compose(&mut buf, b"[NET-CORE] saved Wi-Fi networks not opened: ", &long);
    assert_eq!(cut.len(), LINE_MAX);
    assert_eq!(cut.iter().filter(|&&b| b == b'\n').count(), 1);
    assert!(cut.ends_with(b"x\n"));
}

#[test]
fn every_reason_fits_whole_after_its_head() {
    use crate::autojoin_said::LINE_MAX;
    let head = "[NET-CORE] saved Wi-Fi network not joined: ".len();
    // The longest of nonos_wifi_client's join and store reasons.
    for why in [
        "The network's security is not supported (open, TKIP or Enterprise)",
        "Saved networks not opened, so WPA3 only; this one offers WPA2",
        "Sealed before a kernel, firmware or Secure Boot change",
    ] {
        assert!(head + why.len() < LINE_MAX, "{why}");
    }
}

const JOIN: &str = include_str!("../../../capsule_net_core/src/autojoin/join.rs");
const SAVED: &str = include_str!("../../../capsule_net_core/src/autojoin/saved.rs");

#[test]
fn autojoin_writes_each_line_whole() {
    for (file, src, head) in [
        ("join.rs", JOIN, "b\"[NET-CORE] saved Wi-Fi network not joined: \""),
        ("saved.rs", SAVED, "b\"[NET-CORE] saved Wi-Fi networks not opened: \""),
    ] {
        assert!(!src.contains("say(b\"\\n\")"), "{file} writes a newline on its own");
        let call = src.find("say(super::said::compose(").expect(file);
        assert!(
            src[call..].find(head).is_some_and(|at| at < 120),
            "{file}: the head goes in the one line"
        );
    }
}
