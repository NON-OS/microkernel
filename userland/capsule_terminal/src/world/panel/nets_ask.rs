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
//! The panel's questions to other capsules: the networks, set under the
//! network's rates, and the file store's size, under the memory; asked
//! while it is open, every few seconds.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{nets, Panel};

/// How often the networks are asked while the panel is open, in ms.
const NETS_MS: u64 = 5000;

impl Panel {
    /// Under the network's rates, whether Nym and Tor are up: asked
    /// again every `NETS_MS` while the panel is open, never while shut.
    pub(super) fn ask_nets(&mut self, at_ms: u64, lines: &mut Vec<String>) {
        if !self.open {
            self.nets = None;
            return;
        }
        if self.nets.as_ref().is_none_or(|(asked, _)| at_ms.saturating_sub(*asked) >= NETS_MS) {
            self.nets = Some((at_ms, [nets::nym(), nets::tor(), store()]));
        }
        let after = |l: &[String], w: &str| {
            l.iter().position(|x| x.starts_with(w)).map_or(l.len(), |i| i + 1)
        };
        if let Some((_, [nym, tor, store])) = &self.nets {
            let at = after(lines, "network");
            lines.splice(at..at, [nym.clone(), tor.clone()]);
            let at = after(lines, "memory");
            lines.insert(at, store.clone());
        }
    }
}

/// The file store's line: what its files hold, as the VFS reports it; the
/// store has no size to hold them against (rail::disk), so none is given.
fn store() -> String {
    match crate::rail::disk_query::query().used_kb.value() {
        Some(kb) => format!("store     {} MiB in files", (kb + 512) / 1024),
        None => String::from("store     not answering"),
    }
}
