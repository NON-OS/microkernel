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

//! The start a tool makes (ADR 0006, the route page), run on the host: the
//! root of its child held strictly below the child tree of its run, by one
//! rule for the tool form and the named form, the two steps around the
//! copies in their order, the line, and the kernel call sites.

mod child_root_tests;
mod named_root_tests;
mod no_grant_tests;
mod root_cases;
mod tool_admit_tests;
mod tool_again_fake;
mod tool_again_root_tests;
mod tool_again_tests;
mod tool_child_glue_tests;
mod tool_grant_glue_tests;
mod tool_line_tests;
mod tool_why_tests;
