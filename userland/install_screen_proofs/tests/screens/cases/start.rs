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

//! The screens before a disk is chosen.

use install_screen_proofs::install::state::{Screen, State};
use nonos_blk_client::{Contents, Driver};
use nonos_libc::boot_attest::BootAttest;

use super::{case, Case};
use crate::machine::{disk, state};

pub const START: &[Case] = &[
    case("01_welcome", false, || state(Screen::Welcome)),
    case("01_welcome_prepare", false, || on_nonos(None)),
    case("01_welcome_prepared", false, || on_nonos(Some(0))),
    case("01_welcome_not_prepared", true, || on_nonos(Some(-2))),
    case("01_welcome_no_image", true, || no_image(state(Screen::Welcome))),
    case("01_welcome_no_image_prepare", true, || no_image(on_nonos(None))),
    case("01_welcome_no_image_prepared", true, || no_image(on_nonos(Some(0)))),
    case("01_welcome_no_image_not_prepared", true, || no_image(on_nonos(Some(-2)))),
    case("02_proofs", false, || state(Screen::Proofs)),
    case("02_proofs_development", true, || {
        let mut s = state(Screen::Proofs);
        s.boot.path_only = true;
        s.boot.signature_ok = false;
        s.boot.loader = Some(BootAttest::Refused(203));
        s
    }),
    case("02_proofs_unknown", false, || {
        let mut s = state(Screen::Proofs);
        s.boot.available = false;
        (s.boot.policy, s.boot.loader, s.boot.capsules) = (None, None, None);
        s
    }),
    case("03_disks", false, || state(Screen::Disks)),
    case("03_disks_nonos", false, || State { selected: 1, ..state(Screen::Disks) }),
    case("03_disks_many", false, many),
    case("03_disks_none", false, || State {
        disks: Vec::new(),
        incomplete: true,
        ..state(Screen::Disks)
    }),
    case("03_disks_raid", false, || State {
        disks: Vec::new(),
        incomplete: true,
        raid: true,
        ..state(Screen::Disks)
    }),
];

fn on_nonos(handover: Option<i64>) -> State {
    State { installed: true, handover, ..state(Screen::Welcome) }
}

/// `s` on a boot whose system cannot be written to a disk.
pub fn no_image(s: State) -> State {
    let why = "the bootloader handed over no trailer or boot-root record, and a disk without them would not boot";
    State { image: None, notice: Some(why.into()), ..s }
}

fn many() -> State {
    let mut s = state(Screen::Disks);
    let mut stick = disk(Driver::Ahci, "KINGSTON SA400S37", "50026B7", 0, Contents::Unread(-5));
    (stick.device, stick.size) = (None, 240_057_409_536);
    stick.fault = Some("it may be the disk this boot came from".into());
    let mut large = disk(Driver::Nvme, "INTEL SSDPE2KX040T8", "PHLJ9", 0, Contents::Unknown);
    (large.device, large.size, large.block) = (None, 4_000_787_030_016, 4096);
    large.fault = Some("this disk uses 4096-byte blocks, and NONOS lays its partition table out in 512-byte ones, which firmware would not find here".into());
    let mut none = disk(Driver::Ahci, "", "", 0, Contents::Unknown);
    (none.device, none.identity) = (None, None);
    none.fault =
        Some("SATA controller found, no disk on it (empty, or its driver did not start)".into());
    let blank = disk(Driver::VirtioBlk, "", "", 64_424_509_440, Contents::Blank);
    s.disks.extend([blank, stick, large, none]);
    s.selected = 4;
    (s.incomplete, s.raid) = (true, true);
    s
}
