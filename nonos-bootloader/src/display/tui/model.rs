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

//! What the boot screens show, as data the loader fills from what it really
//! read: the menu, the checks as they run and a refusal. A field the loader
//! has no source for is None, and no screen and no mirror draws it; nothing
//! here is a sample or a default standing in for a value.

/// The release this loader belongs to (display/version.rs).
#[derive(Clone, Copy)]
pub struct Release<'a> {
    pub version: &'a [u8],
    pub channel: &'a [u8],
}

/// The machine as the checks of the loader found it before the menu.
#[derive(Clone, Copy, Default)]
pub struct Machine<'a> {
    pub secure_boot: Option<bool>,
    pub platform_key: Option<bool>,
    pub signature_db: Option<bool>,
    pub tpm: Option<bool>,
    pub rollback_counter: Option<bool>,
    pub hardware_rng: Option<bool>,
    pub release_keys: Option<usize>,
    pub self_test: Option<bool>,
    /// UMIP, which only an x86 CPU reports.
    pub umip: Option<bool>,
    /// The policy this loader was built with: its floor.
    pub build_floor: Option<&'a [u8]>,
    /// The kind of disk the loader was read from.
    pub boot_from: Option<&'a [u8]>,
    /// The live GOP mode, width by height.
    pub display: Option<(u32, u32)>,
}

/// What Enter does on an entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryKind {
    /// Boots under a policy.
    Boot,
    /// Switches a setting the firmware keeps, and stays in the menu.
    Toggle { on: bool },
    /// Powers off.
    Power,
}

/// A requirement of an entry, and whether this machine meets it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Need<'a> {
    pub name: &'a [u8],
    pub met: bool,
}

#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub label: &'a [u8],
    pub about: &'a [u8],
    /// What is checked before the kernel runs, in short words.
    pub spec: &'a [u8],
    pub kind: EntryKind,
    /// The policy the entry boots under; None for an entry that boots nothing.
    pub policy: Option<&'a [u8]>,
    /// What the policy needs from this machine (bootmenu/ready.rs).
    pub needs: &'a [Need<'a>],
    /// A protection switched off, drawn as a danger.
    pub danger: bool,
}

impl Entry<'_> {
    /// Whether the entry boots on this machine: None when it boots nothing.
    pub fn ready(&self) -> Option<bool> {
        self.policy.map(|_| self.needs.iter().all(|n| n.met))
    }

    pub fn missing(&self) -> impl Iterator<Item = &[u8]> + '_ {
        self.needs.iter().filter(|n| !n.met).map(|n| n.name)
    }
}

/// The boot menu.
#[derive(Clone, Copy)]
pub struct Menu<'a> {
    pub release: Release<'a>,
    pub machine: Machine<'a>,
    pub entries: &'a [Entry<'a>],
    pub sel: usize,
    pub default: usize,
    /// Seconds before the default entry starts; 0 once a key held it.
    pub remaining_s: u32,
    pub total_s: u32,
    /// The detail of the selected entry is open.
    pub detail: bool,
}

impl<'a> Menu<'a> {
    pub fn selected(&self) -> Option<&Entry<'a>> {
        self.entries.get(self.sel)
    }

    pub fn default_entry(&self) -> Option<&Entry<'a>> {
        self.entries.get(self.default)
    }
}

/// A check of the kernel, as the ledger holds it (display/boot/ledger).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Pending,
    Running,
    /// Not checked under this policy.
    Unchecked,
    Passed,
    Refused,
}

#[derive(Clone, Copy)]
pub struct Check<'a> {
    pub label: &'a [u8],
    /// What the check found, once it has passed.
    pub value: &'a [u8],
    pub state: State,
    /// How long the check took, measured, once it has settled.
    pub ms: Option<u32>,
    /// When it settled, in milliseconds since the loader clock started.
    pub at_ms: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Running,
    Verified,
    /// The check at this index refused the boot.
    Refused(usize),
}

/// The checks of the kernel, in the order the loader runs them.
#[derive(Clone, Copy)]
pub struct Verify<'a> {
    pub release: Release<'a>,
    pub checks: &'a [Check<'a>],
    pub outcome: Outcome,
    /// Milliseconds from the start of the loader clock to the verdict.
    pub elapsed_ms: Option<u32>,
    pub display: Option<(u32, u32)>,
}

impl Verify<'_> {
    pub fn passed(&self) -> usize {
        self.checks.iter().filter(|c| c.state == State::Passed).count()
    }

    /// Checks left out, by the policy or because their source is not there.
    pub fn unchecked(&self) -> usize {
        self.checks.iter().filter(|c| c.state == State::Unchecked).count()
    }

    /// Checks the mark is lit for: those that passed, and all of them once the
    /// kernel takes over.
    pub fn lit(&self) -> usize {
        if self.outcome == Outcome::Verified {
            return self.checks.len();
        }
        self.passed()
    }

    /// The longest settled check, the scale for a row of time bars.
    pub fn longest_ms(&self) -> u32 {
        self.checks.iter().filter_map(|c| c.ms).max().unwrap_or(0)
    }
}

/// A refused boot, in the words of display/boot/refusal.
#[derive(Clone, Copy)]
pub struct Refusal<'a> {
    pub title: &'a [u8],
    pub what: &'a [u8],
    pub remedy: &'a [u8],
    /// The reason the refusal site gave, as it gave it.
    pub reason: &'a [u8],
    /// The checks up to the refusal, when the ledger was the screen.
    pub checks: Option<Verify<'a>>,
    /// Seconds before the restart the refusal is held for (refusal/hold.rs).
    pub restart_in_s: Option<u32>,
}
