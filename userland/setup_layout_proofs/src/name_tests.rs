// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Setup writes the name of the system as the logo has it, NØNOS. The logger
//! and code names keep the ASCII one; a literal with a newline is a log line,
//! which `literals` leaves out. The other windows that are clean say it the same.

use crate::literals::literals;

const DRAWN: [&str; 2] = ["../capsule_setup_wizard/src", "../policy_proto/src/apps"];

#[test]
fn no_text_of_setup_writes_the_name_without_its_stroke() {
    let mut written = 0;
    for dir in DRAWN {
        for bytes in [true, false] {
            for l in literals(dir, bytes) {
                assert!(!l.text.contains("NONOS"), "{dir}/{}: {}", l.file, l.text);
                written += l.text.matches("N\u{D8}NOS").count();
            }
        }
    }
    assert!(written >= 14, "the scan found the name: {written}");
}

/// Sources whose every line is drawn, beside names a program reads: a build
/// variable, or a tag that goes on the wire.
const SAID: [&str; 5] = [
    "../capsule_app_store/src",
    "../capsule_audio_player/src",
    "../capsule_desktop_shell/src",
    "../capsule_terminal/src",
    "../capsule_text_editor/src",
];

#[test]
fn no_text_of_a_window_writes_the_name_without_its_stroke() {
    for dir in SAID {
        let mut written = 0;
        for l in [true, false].into_iter().flat_map(|bytes| literals(dir, bytes)) {
            let said = l.text.replace("NONOS_", "").replace("NONOS-ping", "");
            assert!(!said.contains("NONOS"), "{dir}/{}: {}", l.file, l.text);
            written += l.text.matches("N\u{D8}NOS").count();
        }
        assert!(written > 0, "{dir}: the scan found the name");
    }
}

/// No driver takes a USB Wi-Fi adapter, so setup never sends anyone for one.
#[test]
fn setup_points_at_no_adapter_without_a_driver() {
    let lines = literals(DRAWN[0], true);
    assert!(!lines.iter().any(|l| l.text.contains("USB Wi-Fi")));
    assert!(lines.iter().any(|l| l.text.starts_with("Use Ethernet or USB tethering")));
}
