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

//! The verdicts on a DMA hand-off record (dma_rule.rs): why one is refused,
//! one reason a rule with the words a refusal prints, and what an accepted
//! one gives the kernel.

/// Why a DMA hand-off was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaRefusal {
    Magic,
    Preboot,
    /// A reserved byte or flag bit set, or an entry past `count` not zero.
    Reserved,
    /// `count` past the table, or overflow with the table not full.
    Count,
    /// An entry's reason is not one of scanout, unstopped and boot disk.
    Reason,
    /// The same endpoint listed twice.
    Duplicate,
    /// More than one boot disk.
    BootDisks,
    /// A scanout range that is not the framebuffer rounded out to pages, or
    /// one with no scanout endpoint to own it.
    Scanout,
    /// An endpoint would not stop, under the Hardened profile.
    Unstopped,
}

impl DmaRefusal {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Magic => "bad magic",
            Self::Preboot => "unknown firmware protection state",
            Self::Reserved => "reserved field set",
            Self::Count => "endpoint count out of range",
            Self::Reason => "unknown endpoint reason",
            Self::Duplicate => "endpoint listed twice",
            Self::BootDisks => "more than one boot disk",
            Self::Scanout => "scanout is not the framebuffer",
            Self::Unstopped => "an endpoint would not stop (Hardened)",
        }
    }
}

/// A record that passed every rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DmaAccepted {
    /// False under overflow: no entry is trusted, and every endpoint but the
    /// framebuffer's owner is blocked.
    pub entries_trusted: bool,
    /// Endpoints that would not stop, to be blocked and named.
    pub unstopped: u8,
    /// The scanout range, base and length, when one endpoint owns it.
    pub scanout: Option<(u64, u64)>,
    pub preboot: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaVerdict {
    /// The loader set no DMA_HANDOFF flag.
    Absent,
    Accepted(DmaAccepted),
    Refused(DmaRefusal),
}
