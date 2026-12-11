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

//! A thought grants, and what it asks for.

use alloc::vec::Vec;

/// A label: the capability that covers a folder, a mail account, a
/// browser profile or a note, and every memory record taken from it.
pub type Label = u64;

/// What a thought holds. `labels` is sorted and has no repeats; only
/// `Grants::new` and `narrow` make one, so that always holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grants {
    labels: Vec<Label>,
    /// Bit `t` set lets the thought call tool `t`.
    pub tools: u64,
    /// The network, none by default.
    pub network: bool,
}

impl Grants {
    /// Nothing at all: no label, no tool, no network.
    pub const NONE: Grants = Grants { labels: Vec::new(), tools: 0, network: false };

    /// Grants over `labels` (in any order, repeats dropped), `tools` and
    /// `network`.
    pub fn new(mut labels: Vec<Label>, tools: u64, network: bool) -> Grants {
        labels.sort_unstable();
        labels.dedup();
        Grants { labels, tools, network }
    }

    /// The granted labels, sorted.
    pub fn labels(&self) -> &[Label] {
        &self.labels
    }

    /// Whether `l` is granted.
    pub fn covers(&self, l: Label) -> bool {
        self.labels.binary_search(&l).is_ok()
    }
}

/// What a thought asks to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Open something under a label: a folder, a file in it.
    Open(Label),
    /// Recall memory records under a label.
    Recall(Label),
    /// Call a tool.
    Tool(u8),
    /// Reach the network.
    Network,
}

/// A refused request, as it is recorded: what was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(pub Request);
