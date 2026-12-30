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

//! The calls of an app to the desktop services (app_skeleton wire/), held
//! to a bound, and the ones made once more when no answer came; and the new
//! binding a window asks for when a present held its buffer for long.

#[path = "../../../app_skeleton/src/wire/constants.rs"]
mod constants;

#[path = "../../../app_skeleton/src/wire/answer.rs"]
mod answer;

#[path = "../../../app_skeleton/src/runner/unstick_rule.rs"]
mod unstick_rule;

#[path = "../../../app_skeleton/src/runner/unshown_rule.rs"]
mod unshown_rule;

mod person_calls_tests;
mod tests;
mod unshown_tests;
mod unstick_tests;
