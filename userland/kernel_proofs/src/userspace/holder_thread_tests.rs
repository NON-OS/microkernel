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

//! A token made where the kernel lets one be made, under `crate::userspace`,
//! read into the record of its process and never handed to a thread of it
//! (the sign page of the ADR 0006 plan, condition 1).

use super::sign_holder::LocalSignHolder;
use crate::security::local_build::holder_kind::HolderKind;
use crate::security::local_build::pcb_hold::LocalHold;

#[test]
fn the_record_keeps_the_kind_of_the_token_and_a_thread_gets_none() {
    let made = [
        (LocalSignHolder::linux_install(), HolderKind::LinuxInstall),
        (LocalSignHolder::terminal(), HolderKind::Terminal),
        (LocalSignHolder::spawn_proof(), HolderKind::SpawnProof),
    ];
    for (holder, kind) in made {
        let process = LocalHold::unmarked();
        process.record_holder(&holder);
        let thread = LocalHold::unmarked();
        thread.inherit_from(&process);
        assert_eq!(process.holder_kind(), Some(kind));
        assert!(thread.holder_kind().is_none(), "a thread of {kind:?} holds it");
    }
}
