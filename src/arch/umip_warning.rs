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

//! The x86 CPU protection floor and its UMIP warning.

/// Return a CPU floor refusal or whether x86 UMIP is unavailable.
#[cfg(target_arch = "x86_64")]
pub(crate) fn umip_warning(release: bool) -> Result<bool, &'static str> {
    let flags =
        crate::memory::mmu::protection_flags().map_err(|_| "MMU protection flags unavailable")?;
    match flags.release_boot_refusal(release) {
        Some(reason) => Err(reason),
        None => Ok(!flags.umip_enabled),
    }
}

/// Other architectures apply their CPU restrictions during their own bring-up.
#[cfg(not(target_arch = "x86_64"))]
pub(crate) fn umip_warning(_release: bool) -> Result<bool, &'static str> {
    Ok(false)
}
