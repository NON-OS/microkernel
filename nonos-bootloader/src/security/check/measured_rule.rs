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

//! When the loader may say measured boot is active (NKA-2026-068). One probe
//! extend proves only that the TPM answers: a TPM with a SHA-1 bank alone
//! answers, and its PCRs are ones the verdict of the kernel cannot replay. Active
//! means the probe went in, SHA-256 is among the active banks, and the
//! firmware keeps a crypto-agile event log, the log the kernel replays.
//! Pure, so the host proofs hold it.

/// EFI_TCG2_BOOT_HASH_ALG_SHA256, the active-bank bit for SHA-256.
pub const SHA256_BANK: u32 = 0x0000_0002;

/// What the TCG2 protocol answered after the probe.
pub struct Tcg2State {
    /// The active PCR banks, or None when the call failed.
    pub banks: Option<u32>,
    /// A crypto-agile (TCG_2) event log is there.
    pub agile_log: bool,
}

pub fn measured(probe_extended: bool, state: &Tcg2State) -> bool {
    probe_extended && state.banks.is_some_and(|b| b & SHA256_BANK != 0) && state.agile_log
}
