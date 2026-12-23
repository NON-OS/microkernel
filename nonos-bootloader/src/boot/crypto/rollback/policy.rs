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

//! The floor's policy at boot: the release policy key this loader was built
//! with, and the release's approvals of the floor's writes, read from
//! `\EFI\nonos\floor.approval` beside the loader (approval_file.rs). A file missing or of
//! another shape approves nothing: the protected pair can still be read, and
//! nothing writes it until the release ships approvals for this machine's
//! PCR 4. PCR 4 is logged, the value a release or `make dev-floor-approve`
//! approves, and approvals a development scratch key signed say so. A PCR 4 no
//! approval covers is said as a warning: that boot holds the floor and raises
//! nothing.

use core::sync::atomic::{AtomicBool, Ordering};

use uefi::prelude::*;

use super::approval_file::floor_approval_file;
use crate::log::logger::{log_info_st, log_warn_st};
use crate::security::{floor_state, read_pcr4, release_policy, Approvals, Policy};

pub(super) fn floor_policy(st: &mut SystemTable<Boot>) -> Option<Policy> {
    let approvals = floor_approval_file(st).and_then(Approvals::parse).unwrap_or(Approvals::NONE);
    /* The floor is read and then raised: said once a boot. */
    if !SAID.swap(true, Ordering::AcqRel) {
        say(st, &approvals);
    }
    release_policy(approvals)
}

/// Whether this boot finds the floor kept, or begins it: read before the
/// menu, so an entry that stops without one says so there.
pub fn floor_comes(st: &SystemTable<Boot>) -> bool {
    let bs = st.boot_services();
    let approvals = floor_approval_file(st).and_then(Approvals::parse);
    let covered = approvals.zip(read_pcr4(bs)).is_some_and(|(a, pcr4)| a.cover(&pcr4));
    floor_state(bs).is_some_and(|s| s.comes(covered))
}

static SAID: AtomicBool = AtomicBool::new(false);
/// Whether an approval covers this boot's PCR 4, as said once a boot.
static COVERED: AtomicBool = AtomicBool::new(false);

/// Whether an approval covers this boot's PCR 4 (raise_rule).
pub(super) fn path_covered() -> bool {
    COVERED.load(Ordering::Acquire)
}

fn say(st: &mut SystemTable<Boot>, approvals: &Approvals) {
    if let Some(pcr4) = read_pcr4(st.boot_services()) {
        let mut hex = alloc::string::String::with_capacity(64);
        for b in pcr4 {
            hex.push_str(&alloc::format!("{:02x}", b));
        }
        log_info_st(st, "rollback", &alloc::format!("floor PCR 4 {}", hex));
        /* A boot path the release did not approve: the floor is read and
         * held, nothing raises it, and the shadow keeps the index for the
         * next boot on an approved path. */
        let covered = approvals.cover(&pcr4);
        COVERED.store(covered, Ordering::Release);
        if !covered {
            log_warn_st(
                st,
                "rollback",
                &alloc::format!(
                    "floor approvals: none for PCR 4 {}; the floor is held, not raised",
                    hex
                ),
            );
        }
    }
    if approvals.dev() {
        log_info_st(st, "rollback", "floor approvals: dev scratch key");
    }
}
