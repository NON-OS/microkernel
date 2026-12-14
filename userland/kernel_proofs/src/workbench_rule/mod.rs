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

/*
 * The decisions of the developer workbench, run on the host: the kernel
 * files, checked against a transcription of formal/Formal/Workbench.lean.
 */

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod consent_enrol_tests;
#[cfg(test)]
mod consent_kept_len_tests;
#[cfg(test)]
mod consent_persist_tests;
#[cfg(test)]
mod consent_pin_tests;
#[cfg(test)]
mod consent_publish_tests;
#[cfg(test)]
mod consent_quote_tests;
#[cfg(test)]
mod consent_restore_record_tests;
#[cfg(test)]
mod consent_screen_tests;
#[cfg(test)]
mod consent_seal_order_tests;
#[cfg(test)]
mod consent_shell_keep_tests;
#[cfg(test)]
mod consent_sources;
#[cfg(test)]
mod cred_tests;
#[cfg(test)]
mod enrol_tests;
#[cfg(test)]
#[path = "../../../../src/security/workbench/ask/enrol_words.rs"]
mod enrol_words;
#[cfg(test)]
#[path = "../../../../src/security/workbench/ask/publish.rs"]
mod publish;
#[cfg(test)]
mod publish_tests;
#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod record_tests;
#[path = "../../../../src/security/workbench/rule/mod.rs"]
pub mod rule;
#[cfg(test)]
mod spawn_word_tests;
#[cfg(test)]
mod tests;
