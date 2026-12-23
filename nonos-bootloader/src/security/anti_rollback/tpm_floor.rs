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

//! What the TPM says of the rollback floor, each answer under its own name: a
//! TPM that is there and gives no floor is never taken for no TPM. Where a
//! floor may have been lost the boot stops; the ways on are a TPM clear, and
//! Recovery, which a person chooses at the keyboard. Pure.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TpmFloor {
    Read(u64),
    Absent,
    /// This loader was built without a release key, so it can read none.
    NoKey,
    /// Nothing was ever written, and this boot cannot write it: no approval
    /// for the boot path, an owner password of another system, or an index
    /// the firmware itself holds. No floor is lost.
    NotStarted,
    /// The TPM is there and does not answer, and nothing tells of a floor in it.
    Silent,
    /// Another system, or a loader with another release key, defined an index
    /// of the pair.
    Taken,
    /// The pair was written and gives no floor.
    Broken,
    /// The counter was written and its base is gone, or was put back empty.
    BaseDeleted,
}

/// The words for a TPM without a floor: in the log, on the screen, and as the
/// reason of a boot that stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoFloor {
    pub log: &'static str,
    pub panel: &'static [u8],
    pub stop: &'static str,
}

impl TpmFloor {
    /// What the floor rule is given: the floor, or none; `Err` stops the boot.
    /// `signs`: the profile runs signed kernels alone. `recovery`: it is the
    /// Recovery entry. A silent TPM stops where the `shadow` of the data volume
    /// tells of a floor here; elsewhere it is a machine that never had one.
    pub fn for_rule(
        self,
        signs: bool,
        recovery: bool,
        shadow: Option<u64>,
    ) -> Result<Option<u64>, NoFloor> {
        match self {
            Self::Read(floor) => Ok(Some(floor)),
            Self::Absent | Self::NoKey | Self::NotStarted => Ok(None),
            Self::Silent if shadow.is_none() => Ok(None),
            Self::Taken | Self::Broken | Self::Silent if recovery || !signs => Ok(None),
            Self::BaseDeleted if !signs => Ok(None),
            Self::Taken | Self::Broken | Self::Silent | Self::BaseDeleted => {
                Err(self.words(shadow))
            }
        }
    }

    pub const fn words(self, shadow: Option<u64>) -> NoFloor {
        let (log, panel, stop): (_, &[u8], _) = match self {
            Self::Read(0) => (
                "the tpm floor is at 0: it holds nothing back yet",
                b"The rollback floor in the TPM is still at 0",
                "",
            ),
            Self::Read(_) => ("tpm floor read", b"The TPM holds the rollback floor", ""),
            Self::Absent => (
                "no TPM: it holds no floor",
                b"No TPM: it holds no rollback floor",
                "TPM rollback floor missing: no TPM 2.0",
            ),
            Self::NoKey => (
                "this loader was built without a release key: it uses no tpm floor",
                b"This loader has no release key: it keeps no rollback floor in the TPM",
                "TPM rollback floor missing: this loader has no release key",
            ),
            Self::NotStarted => (
                "a TPM is there; no floor could be started in it on this boot path",
                b"The TPM holds no rollback floor: none could be started on this boot path",
                "TPM rollback floor missing: none could be started on this boot path",
            ),
            Self::Silent => (
                "the TPM is there and does not answer",
                b"The TPM does not answer: no rollback floor could be read from it",
                "TPM does not answer",
            ),
            Self::Taken => (
                "another system or release key defined the place of the tpm floor",
                b"The place of the rollback record in the TPM is of another system or key",
                "TPM rollback record of another system or release key",
            ),
            Self::Broken => (
                "the tpm floor was written and cannot be read",
                b"The rollback record in the TPM cannot be read",
                "TPM rollback record unreadable",
            ),
            Self::BaseDeleted => (
                "the tpm floor base was deleted; its counter remains",
                b"The rollback record in the TPM was deleted",
                if matches!(shadow, Some(1..)) {
                    "TPM rollback record deleted; the one on the disk remains"
                } else {
                    "TPM rollback record deleted"
                },
            ),
        };
        NoFloor { log, panel, stop }
    }
}
