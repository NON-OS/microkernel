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

//! A Recovery boot starts no network card driver, no network service and
//! no tool that fetches over the network, and keeps what Safe Mode alone
//! leaves off; a Standard boot refuses none of them.

use super::profile_refuse::refused;
use crate::boot::handoff::BootProfile;
use crate::services::registry::nics::NICS;

#[test]
fn recovery_starts_nothing_that_reaches_a_network() {
    let mut names: Vec<&str> = NICS.iter().map(|(card, _)| *card).collect();
    names.extend(["net.core", "net.l2", "net.dns", "tool.model-fetch"]);
    assert!(NICS.len() > 4, "the table of cards is there");
    for name in names {
        assert!(refused(BootProfile::Recovery, name), "{name} starts in Recovery");
        assert!(!refused(BootProfile::Standard, name), "{name} refused in Standard");
    }
}

#[test]
fn recovery_keeps_what_safe_mode_alone_leaves_off() {
    for name in ["driver.hda0", "audio.server", "app.files", "app.text_editor.1", "terminal"] {
        assert!(!refused(BootProfile::Recovery, name), "{name} refused in Recovery");
    }
    assert!(refused(BootProfile::Safe, "driver.hda0"));
}
