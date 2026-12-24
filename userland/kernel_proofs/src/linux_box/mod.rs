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

//! The Linux box (userland/capsule_linux_box) as the kernel starts it:
//! the words `tool.linux.box` takes, the rights the box holds, and who may
//! start it.

#[path = "../../../../src/userspace/tool_capsules/box_words.rs"]
mod box_words;

#[cfg(test)]
mod rights_tests;
#[cfg(test)]
mod words_tests;
