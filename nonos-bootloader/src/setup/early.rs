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

//! What saved settings change before the kernel is checked: the resolution,
//! the boot menu, the DMA consent and the policy the kernel is checked under.
//! Read once, when the display comes up.

use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;
use uefi::prelude::*;

use super::model::mode_size;
use super::saved::{Loaded, Settings, Unsaved};
use super::table::WAITS_S;
use crate::boot_entry::{drop_old_consent, old_consent, EMULATION_CONSENT};
use crate::display::gop::change;
use crate::handoff::types::setup::{Choices, DEFAULTS, ENTRY, MODE, START, WAIT};
use crate::log::logger::{log_info, log_warn};
use crate::menu::{MenuAction, SecurityMode};

static LOADED: Mutex<Loaded> = Mutex::new(Loaded::None);
static ASKED: AtomicBool = AtomicBool::new(false);
/// The DMA consent of this boot, kept or not.
static DMA: AtomicBool = AtomicBool::new(false);
/// Hardened came from the saved policy, not from the menu entry.
static RAISED: AtomicBool = AtomicBool::new(false);

/// Read the saved settings, say on serial when they are refused, and set
/// the resolution they name.
pub fn early(st: &SystemTable<Boot>) {
    let loaded = super::store::load(st.boot_services(), st.runtime_services());
    *LOADED.lock() = loaded;
    match loaded {
        Loaded::None => log_info("setup", "no saved settings"),
        Loaded::Kept { sealed: true, .. } => {
            log_info("setup", "saved settings taken, sealed by the TPM")
        }
        Loaded::Kept { sealed: false, .. } => {
            log_info("setup", "saved settings taken, not sealed: no TPM")
        }
        Loaded::Refused { why, hardened } => {
            log_warn("setup", core::str::from_utf8(why.words()).unwrap_or("refused"));
            log_warn("setup", "the defaults are used");
            if hardened {
                log_warn(
                    "setup",
                    "they ask for Hardened: it holds until a person decides in setup",
                );
            }
        }
    }
    DMA.store(loaded.dma(), Ordering::Relaxed);
    move_old_consent(st, &loaded);
    if let Some(size) = mode_size(kept().get(MODE)) {
        if !change::set(st.boot_services(), size) {
            log_warn("setup", "the saved resolution is not offered; the native one is used");
        }
    }
}

/// A loader before this one kept the consent in a variable of its own. On a
/// machine with no record yet it is taken once into one; anywhere else the
/// record alone counts. A record that cannot be written leaves it for the
/// next boot.
fn move_old_consent(st: &SystemTable<Boot>, loaded: &Loaded) {
    let rt = st.runtime_services();
    let Some(on) = old_consent(rt) else { return };
    if on && *loaded == Loaded::None && !switch_dma(st, true) {
        return;
    }
    drop_old_consent(rt);
}

/// Whether devices may reach all memory on this boot where no IOMMU is used.
pub fn dma_consent() -> bool {
    EMULATION_CONSENT || DMA.load(Ordering::Relaxed)
}

/// Switch the consent from the boot menu. It holds for this boot in any
/// case; whether it is kept for the next one too. Refused settings are not
/// written over from here: setup shows them to the person first.
pub fn switch_dma(st: &SystemTable<Boot>, on: bool) -> bool {
    DMA.store(on, Ordering::Relaxed);
    let mut loaded = LOADED.lock();
    let settings = match *loaded {
        Loaded::Kept { settings, .. } => Settings { dma: on, ..settings },
        Loaded::None => Settings { choices: DEFAULTS, dma: on, by_menu: true },
        Loaded::Refused { .. } => return !on,
    };
    let bs = st.boot_services();
    let sealed = match super::store::save(bs, st.runtime_services(), &settings) {
        Ok(sealed) => sealed,
        /* Kept; the next boot counts it. */
        Err(Unsaved::Count) => true,
        Err(_) => return false,
    };
    *loaded = Loaded::Kept { settings, sealed };
    true
}

pub(super) fn loaded() -> Loaded {
    *LOADED.lock()
}

pub(super) fn kept() -> Choices {
    loaded().choices().unwrap_or(DEFAULTS)
}

/// A person asked for setup, in the menu or during the checks.
pub fn ask() {
    ASKED.store(true, Ordering::Relaxed);
}

pub fn asked() -> bool {
    ASKED.load(Ordering::Relaxed)
}

pub fn menu_always() -> bool {
    kept().get(START) == 1
}

pub fn default_wait_s() -> u32 {
    WAITS_S[kept().get(WAIT) as usize]
}

/// What starts when no key is pressed; None for the default of the build.
pub fn default_action() -> Option<MenuAction> {
    match kept().get(ENTRY) {
        1 => Some(MenuAction::SafeMode),
        2 => Some(MenuAction::NetworkIsolated),
        3 => Some(MenuAction::Recovery),
        _ => None,
    }
}

/// The mode the kernel is checked under: a saved Hardened raises Standard,
/// and so do refused settings that ask for it.
/// Not when setup was asked for, or a machine that no longer meets Hardened
/// could never be set back.
pub fn harden(mode: SecurityMode) -> SecurityMode {
    let raised = mode == SecurityMode::Standard && loaded().hardened() && !asked();
    RAISED.store(raised, Ordering::Relaxed);
    if raised {
        SecurityMode::Hardened
    } else {
        mode
    }
}

/// Hardened is asked for by the policy of setup, on a Standard entry.
pub(super) fn raise() {
    RAISED.store(true, Ordering::Relaxed);
}

/// Whether the checks of this boot are Hardened because of setup alone.
pub fn raised() -> bool {
    RAISED.load(Ordering::Relaxed)
}

/// Whether the Standard entry will be checked as Hardened.
pub fn will_raise() -> bool {
    loaded().hardened()
}

/// Whether the saved settings keep nothing on a disk.
pub fn keeps_nothing() -> bool {
    kept().keeps_nothing()
}
