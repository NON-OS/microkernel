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

//! The shell pure trusted-path rules, under the `state` path they name
//! each other by.

#[path = "../../../capsule_desktop_shell/src/state/attention.rs"]
pub mod attention;
#[cfg(test)]
#[path = "../../../capsule_desktop_shell/src/state/ctx/consent_guard.rs"]
pub mod consent_guard;
#[path = "../../../capsule_desktop_shell/src/state/dialog_keys.rs"]
pub mod dialog_keys;
#[path = "../../../capsule_desktop_shell/src/state/input_menu.rs"]
pub mod input_menu;
#[path = "../../../capsule_desktop_shell/src/state/input_menu_rule.rs"]
pub mod input_menu_rule;
#[path = "../../../capsule_desktop_shell/src/state/input_names.rs"]
pub mod input_names;
#[path = "../../../capsule_desktop_shell/src/state/input_offers.rs"]
pub mod input_offers;
#[path = "../../../capsule_desktop_shell/src/state/input_source_rule.rs"]
pub mod input_source_rule;
#[path = "../../../capsule_desktop_shell/src/state/notify.rs"]
pub mod notify;
#[path = "../../../capsule_desktop_shell/src/state/power_off.rs"]
pub mod power_off;
#[path = "../../../capsule_desktop_shell/src/state/review_ask.rs"]
pub mod review_ask;
#[path = "../../../capsule_desktop_shell/src/state/review_words.rs"]
pub mod review_words;
#[path = "../../../capsule_desktop_shell/src/state/toast/mod.rs"]
pub mod toast;
#[path = "../../../capsule_desktop_shell/src/state/trust_ask.rs"]
pub mod trust_ask;
#[path = "../../../capsule_desktop_shell/src/state/trust_words.rs"]
pub mod trust_words;
#[path = "../../../capsule_desktop_shell/src/state/trusted_rule.rs"]
pub mod trusted_rule;
#[path = "../../../capsule_desktop_shell/src/state/lock/veil.rs"]
pub mod veil;

pub use notify::NotifyLevel;
