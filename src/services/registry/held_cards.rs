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

//! Which stack each network card is held to (held.rs says why).

use super::super::nics::{Link, NICS};

/// The stack a network card is held to, when `endpoint` is one. The cards
/// come from nics.rs, so a card the stack binds is never left unheld.
pub(crate) fn card_callers(endpoint: &str) -> Option<&'static [&'static str]> {
    let (_, link) = NICS.iter().find(|(card, _)| *card == endpoint)?;
    Some(callers(*link))
}

/*
 * The decision alone, over the link and nothing of those of the kernel, so it is
 * proved as it is (kernel_proofs' Kani harnesses, and verification Lean
 * over the same file): net.raw reaches a card exactly when it is the lab
 * card, and net.core and net.l2 never reach the lab card.
 */

/// Who may reach a card that carries frames over `link`.
pub(crate) fn callers(link: Link) -> &'static [&'static str] {
    match link {
        Link::Wired => WIRED_STACK,
        Link::Wifi => WIFI_STACK,
        Link::Lab => LAB_CARD,
    }
}

/// net.core carries the frames and asks each card for its link; net.l2 finds
/// the wired cards.
const WIRED_STACK: &[&str] = &["net.core", "net.l2"];
/// A Wi-Fi card answers net.core, which carries its frames, and the panels
/// that scan and join: Settings, in its first window or a later one
/// (`src/userspace/capsule_settings/spawn.rs`), and the setup wizard. net.l2
/// binds only a wired card.
const WIFI_STACK: &[&str] =
    &["net.core", "app.settings", "app.settings.1", "app.settings.2", "app.setup_wizard"];
/// The lab card answers net.raw alone: it sends what its clients built and
/// captures what the card hears. No stack and no panel reaches it, and
/// net.raw is on the list of no other card, so it never reaches the person.
const LAB_CARD: &[&str] = &["net.raw"];
