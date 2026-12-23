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

//! The model of the menu (display/tui/model.rs) filled from what the loader
//! read: the entries, what each needs from this machine, the platform facts,
//! the timer. The display and the lines both draw it.

use super::entries::{Pick, ENTRIES};
use super::ready::{needs, needs_floor, policy_of};
use super::state::Frame;
use crate::display::gop::{get_dimensions, is_initialized};
use crate::display::tui::model::{Entry, EntryKind, Machine, Menu, Need, Release};
use crate::display::version::{version, CHANNEL};
use crate::menu::{MenuAction, SecurityMode};
use crate::security::SecurityPolicy;

const N: usize = ENTRIES.len();

/// Hand the menu `f` stands for to `show`.
pub(super) fn with(f: &Frame<'_>, show: impl FnOnce(&Menu<'_>)) {
    let mut lists = [[Need { name: b"", met: false }; 8]; N];
    let mut lens = [0usize; N];
    for (i, e) in ENTRIES.iter().enumerate() {
        if let Some(p) = policy_of(e.action, f.setup.raised) {
            let floor = needs_floor(e.action, p).then_some(!f.setup.no_floor);
            for (j, &(name, met)) in needs(f.sec, p, floor).as_slice().iter().enumerate() {
                lists[i][j] = Need { name, met };
                lens[i] = j + 1;
            }
        }
    }
    let entries: [Entry<'_>; N] = core::array::from_fn(|i| {
        let e = &ENTRIES[i];
        let kind = match e.action {
            Pick::DeviceMemory => EntryKind::Toggle { on: !f.setup.dma_consent },
            Pick::Run(MenuAction::Shutdown) => EntryKind::Power,
            Pick::Run(_) => EntryKind::Boot,
        };
        Entry {
            label: e.label,
            about: about(f, e.action).unwrap_or(e.about),
            spec: e.spec,
            kind,
            policy: policy_of(e.action, f.setup.raised).map(word),
            needs: &lists[i][..lens[i]],
            danger: kind == EntryKind::Toggle { on: false },
        }
    });
    let s = f.sec;
    let machine = Machine {
        secure_boot: Some(s.secure_boot_enabled),
        platform_key: Some(s.platform_key_present),
        signature_db: Some(s.signature_database_valid),
        tpm: Some(s.measured_boot_active),
        rollback_counter: Some(s.tpm_counter_ok),
        hardware_rng: Some(s.hardware_rng_available),
        release_keys: Some(s.key_count),
        self_test: Some(s.blake3_health_ok && s.ed25519_health_ok),
        umip: s.umip_available,
        build_floor: Some(word(SecurityPolicy::from_build())),
        boot_from: Some(f.boot.label()),
        display: is_initialized().then(get_dimensions),
    };
    show(&Menu {
        release: Release { version: version(), channel: CHANNEL },
        machine,
        entries: &entries,
        sel: f.sel,
        default: f.default,
        remaining_s: f.remaining_s,
        total_s: f.total_s,
        detail: f.detail,
    });
}

/// What an entry says instead of its sentence while a setting changes what
/// it does.
fn about(f: &Frame<'_>, action: Pick) -> Option<&'static [u8]> {
    match action {
        Pick::DeviceMemory if f.unkept => {
            Some(b"The change was not kept. It holds for this start only.")
        }
        Pick::Run(MenuAction::Boot(SecurityMode::Standard)) if f.setup.raised => {
            Some(b"Checked as Hardened: the saved policy asks for it. K changes it.")
        }
        Pick::Run(MenuAction::Install) if f.setup.keeps_nothing => {
            Some(b"Writes to the disk you choose, also while kernel setup keeps nothing.")
        }
        _ => None,
    }
}

fn word(p: SecurityPolicy) -> &'static [u8] {
    match p {
        SecurityPolicy::Development => b"development",
        SecurityPolicy::Standard => b"standard",
        SecurityPolicy::Hardened => b"hardened",
    }
}
