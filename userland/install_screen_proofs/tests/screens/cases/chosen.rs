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

//! The screens that ask for the word of the chosen disk.

use install_screen_proofs::install::state::{Choice, Screen, State};
use nonos_blk_client::{Contents, Driver};
use nonos_disk::{Keep, NotKept};

use super::{case, Case};
use crate::machine::{disk, samsung, state};
use crate::plans::{installed, kept, planned, planned_with_tools};

pub const CHOSEN: &[Case] = &[
    case("04_erase", true, || confirm(Contents::OtherGpt, "")),
    case("04_erase_typed", true, || confirm(Contents::OtherGpt, "817k")),
    case("04_erase_unknown", true, || confirm(Contents::Unknown, "81")),
    case("04_erase_blank", true, || confirm(Contents::Blank, "817k")),
    case("04_erase_longest", true, longest),
    case("04_erase_toolchains", true, || {
        let mut s = longest();
        planned_with_tools(&mut s);
        s
    }),
    case("04_erase_refused", true, || State {
        prepared: Some(Err(
            "the disk holds 1.0 GB; NONOS needs a disk of at least 2.3 GB (2177 MiB)".into(),
        )),
        ..state(Screen::Confirm)
    }),
    case("04_erase_old_nonos", true, || {
        let keep = Some(Keep::No(NotKept::MadeBefore));
        State { keep, ..confirm(Contents::Nonos, "") }
    }),
    case("05_update", false, || update(Choice::Update, true, "")),
    case("05_update_typed", false, || update(Choice::Update, true, "817k")),
    case("05_update_not_ready", false, || update(Choice::Update, false, "")),
    case("05_update_erase", true, || update(Choice::Erase, true, "")),
    case("06_remove", true, || remove(Ok(()))),
    case("06_remove_refused", true, || {
        remove(Err("its partition table is not one this installer wrote".into()))
    }),
];

pub fn confirm(contents: Contents, typed: &str) -> State {
    let mut s = state(Screen::Confirm);
    s.disks[0] = samsung(contents);
    s.typed = typed.into();
    planned(&mut s);
    s
}

/// A name as long as a drive can give, and the most the plan can say.
fn longest() -> State {
    let mut s = state(Screen::Confirm);
    let model = "MICRON 7450 ENTERPRISE MTFDKCC15T3TFR-1B";
    s.disks[0] =
        disk(Driver::Nvme, model, "WWWWWWWWWWWWWWWWWWWW", 15_362_991_415_296, Contents::Unknown);
    planned(&mut s);
    if let Some(Ok(p)) = &mut s.prepared {
        (p.carried.left_out, p.carried.left_out_bytes, p.carried.skipped) = (4, 312_000_000, 2);
        p.carried.data_left_out = 7;
    }
    s
}

pub fn update(choice: Choice, ready: bool, typed: &str) -> State {
    let mut s = confirm(Contents::Nonos, typed);
    let on_it = installed(s.disks[0].size / 512);
    s.keep = Some(if ready { Keep::Ready(on_it) } else { Keep::NeedsPrepare(on_it) });
    s.choice = choice;
    if choice == Choice::Update {
        s.prepared = None;
        if ready {
            kept(&mut s);
        }
    }
    s
}

pub fn remove(allowed: Result<(), String>) -> State {
    let mut s = state(Screen::Confirm);
    s.disks[0] = samsung(Contents::Nonos);
    (s.choice, s.removal) = (Choice::Remove, Some(allowed));
    s
}
