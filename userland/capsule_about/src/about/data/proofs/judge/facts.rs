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

//! Everything the judge reads, taken in one sample. Plain values, so every
//! rule is proven on the host with inputs no machine has to be made to give.

use alloc::vec::Vec;

use nonos_route_proof::{RouteReport, RouteVerdict};

use super::super::census::Census;
pub use super::super::census::Outside;

/// An enrolled tree: its root, and the epoch the root was signed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tree {
    pub root: [u8; 32],
    pub epoch: u64,
}

/// The kernel's verdict on the loader that started it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loader {
    Measured { measurement: [u8; 32], tree: Tree },
    SelfReported { measurement: [u8; 32], tree: Tree },
    Refused(u32),
    NoEvidence,
    NotYet,
}

impl Loader {
    /// The loader the kernel found in its tree, when it found one.
    pub const fn measurement(&self) -> Option<[u8; 32]> {
        match self {
            Loader::Measured { measurement, .. } | Loader::SelfReported { measurement, .. } => {
                Some(*measurement)
            }
            _ => None,
        }
    }
}

/// What the loader handed over about the kernel, byte for byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    /// 0 no proof verified, 1 a STARK, 2 a tree path alone.
    pub proof: u8,
    pub signature: u8,
    pub attested: u8,
    pub secure_boot: u8,
    pub kernel: [u8; 32],
}

/// Who keeps the floor a kernel is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeper {
    Nobody,
    Disk,
    Tpm,
}

/// Whose keys the kernel was signed with, as the loader found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keys {
    /// Nobody said, or the loader that said so was not measured.
    Unsaid,
    Release,
    Development,
}

/// What the loader handed over about its rollback check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rollback {
    /// No record, or one the kernel refused.
    Unsaid,
    /// The index of this kernel, the floor before it ran, and whose keys
    /// signed it.
    Checked { keeper: Keeper, index: u64, floor: u64, keys: Keys },
}

/// The trees the boot and the spawn gate checked against. An outer `None`
/// is a call that did not answer; an inner one, a gate that checked no tree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trees {
    pub kernel: Option<Tree>,
    pub capsule: Option<Tree>,
}

/// One registry entry with the name and age the process table gives its pid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub pid: u32,
    pub measurement: [u8; 32],
    pub caps: u64,
    pub authority: u8,
    /// The live process, or `None` when the table has none of that pid.
    pub live: Option<Named>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub name: Vec<u8>,
    /// How long after the start of the kernel the program started.
    pub started_ms: Option<u64>,
    /// The mask it holds now, which may differ from the one it was admitted
    /// with.
    pub caps: u64,
}

/// A live process the registry has no entry for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlisted {
    pub pid: u32,
    pub caps: u64,
    pub why: Outside,
    pub named: Named,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Programs {
    pub census: Census,
    pub listed: Vec<Listed>,
    pub unlisted: Vec<Unlisted>,
    /// The registry read filled the whole table the kernel keeps, so more
    /// programs may be running than it names.
    pub full: bool,
}

/// What the boot flags of the kernel say about the reach of devices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dma {
    /// Each device is kept to its own memory.
    Held,
    /// Two devices share a group: what they send to each other is unchecked.
    Shared,
    /// A device can reach memory it was not given.
    Open,
}

/// The four live checks on who holds which authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Live {
    pub claim: &'static str,
    /// What it means when the rule is broken, in a sentence.
    pub broken: &'static str,
    /// `None` when this check could not be settled.
    pub holds: Option<bool>,
    pub found: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub loader: Option<Loader>,
    pub record: Option<Record>,
    /// `None` when the kernel did not answer.
    pub rollback: Option<Rollback>,
    pub trees: Option<Trees>,
    /// `None` when the table or the registry could not be read whole.
    pub programs: Option<Programs>,
    /// The root over the registry entries now, the value a document signs.
    pub registry: Option<[u8; 32]>,
    pub route: RouteVerdict,
    pub report: Option<RouteReport>,
    /// `None` when the kernel did not answer.
    pub dma: Option<Dma>,
    /// Whether this boot keeps what is written.
    pub keeps: Option<bool>,
    pub live: Option<Vec<Live>>,
    /// Milliseconds since the kernel started, to tell how old a document is.
    pub now_ms: Option<u64>,
    /// The format the kernel's proof names in its header, 8 or 7, read from
    /// the trailer the kernel serves; `None` when it served none.
    pub format: Option<u8>,
}

impl Facts {
    /// Whose keys signed this kernel. A development key is believed whoever
    /// names it; the keys of a release only from a loader the TPM measured.
    pub fn keys(&self) -> Keys {
        let path = self.record.is_some_and(|r| r.proof == super::chain::PATH_ONLY);
        match self.rollback {
            _ if path => Keys::Development,
            Some(Rollback::Checked { keys: Keys::Development, .. }) => Keys::Development,
            Some(Rollback::Checked { keys: Keys::Release, .. })
                if matches!(self.loader, Some(Loader::Measured { .. })) =>
            {
                Keys::Release
            }
            _ => Keys::Unsaid,
        }
    }
}
