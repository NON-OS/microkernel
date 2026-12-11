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

//! The tier allowlist of the kernel, which every `qwen` request from a terminal
//! is checked against, a run on the terminal or a window: each word it
//! takes names a tier this personality ships, so a request the kernel
//! admits never reaches `run` as a name nothing answers to.

/*
 * Compiled from the files of the kernel, not a copy of its table.
 */
#[path = "../../../../../../src/userspace/capsule_linux/terminal/tier.rs"]
mod tier;
#[path = "../../../../../../src/userspace/capsule_linux/terminal/tier_words.rs"]
mod tier_words;

mod oracle;
mod ways;
mod words;
