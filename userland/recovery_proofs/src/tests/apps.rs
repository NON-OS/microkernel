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

//! The apps a Recovery boot leaves on: Files and the Editor of the optional
//! apps, and none of the rest; a Standard boot withholds none. The kernel
//! says which profile it runs on its serial line.

use super::bits::{BROWSER, CALCULATOR, EDITOR, FILES, LINUX, MEDIA, STORE, WALLET};
use super::{gate, profile};
use crate::boot::handoff::api::query::{choose, leave};
use crate::boot::handoff::types::flags;
use crate::boot::handoff::types::setup::DEFAULTS;
use crate::sys::serial;

const OPTIONAL: [u32; 8] = [BROWSER, WALLET, STORE, FILES, EDITOR, CALCULATOR, MEDIA, LINUX];

#[test]
fn recovery_keeps_files_and_the_editor_alone() {
    leave(Some(flags::PROFILE_RECOVERY));
    profile::apply();
    let off = gate::take();
    let on: Vec<u32> = OPTIONAL.into_iter().filter(|b| off & b == 0).collect();
    assert_eq!(on, [FILES, EDITOR]);
    assert_eq!(serial::last(), b"[INIT] boot profile: Recovery");
}

#[test]
fn standard_withholds_no_app() {
    leave(Some(0));
    profile::apply();
    assert_eq!(gate::take(), 0);
    assert_eq!(serial::last(), b"[INIT] boot profile: Standard");
}

#[test]
fn a_boot_whose_network_was_left_off_hides_what_needs_one() {
    leave(Some(0));
    choose(Some(DEFAULTS));
    profile::apply();
    choose(None);
    assert_eq!(gate::take(), BROWSER | STORE);
}
