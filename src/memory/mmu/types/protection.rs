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

//! Which ring-0 restrictions are in force, as read back from the hardware.
//!
//! Every field starts false and is only ever written from a register read, so
//! an uninitialised MMU reports no protection rather than the protection it
//! was going to ask for. That direction matters: a caller gating on these
//! flags is deciding whether it is safe to proceed, and the answer it must
//! never get wrong is a false yes.

#[derive(Debug, Clone, Copy, Default)]
pub struct ProtectionFlags {
    pub smep_enabled: bool,
    pub smap_enabled: bool,
    pub nx_enabled: bool,
    pub wp_enabled: bool,
    // UMIP is best-effort: it hardens against SGDT/SIDT/SLDT/SMSW/STR
    // leaks from userspace but is not present on every CPU, so it is
    // tracked here without gating `is_fully_protected`.
    pub umip_enabled: bool,
    // Global pages: not a restriction, but what lets a full flush and a CR3
    // reload differ, so every CPU must answer the same as the boot CPU.
    pub pge_enabled: bool,
}

impl ProtectionFlags {
    /// The state before bring-up has run: nothing claimed, nothing proven.
    pub const fn new() -> Self {
        Self {
            smep_enabled: false,
            smap_enabled: false,
            nx_enabled: false,
            wp_enabled: false,
            umip_enabled: false,
            pge_enabled: false,
        }
    }

    pub const fn is_fully_protected(&self) -> bool {
        self.smep_enabled && self.smap_enabled && self.nx_enabled && self.wp_enabled
    }

    /// State why an x86 release must stop when a required CR4 bit is absent.
    pub fn release_boot_refusal(&self, release: bool) -> Option<&'static str> {
        match (release, self.smep_enabled, self.smap_enabled) {
            (true, false, false) => Some("SMEP and SMAP are required"),
            (true, false, true) => Some("SMEP is required"),
            (true, true, false) => Some("SMAP is required"),
            _ => None,
        }
    }
}
