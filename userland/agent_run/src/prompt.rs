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

//! What the coder is asked.

use alloc::format;
use alloc::string::String;

use crate::lang::Lang;
use crate::sealed::Sealed;

/// The ask for `goal`, the sealed test shown whole, and the failure of the
/// last try when there was one.
pub fn ask(goal: &str, target: &str, sealed: &Sealed, last: Option<&str>) -> String {
    ask_in(Lang::Python, goal, target, sealed, last)
}

/// `ask`, for a file in `lang`.
pub fn ask_in(lang: Lang, goal: &str, target: &str, sealed: &Sealed, last: Option<&str>) -> String {
    let again = match last {
        Some(said) => format!("\nThe last version failed the test with:\n{said}\nFix it.\n"),
        None => String::new(),
    };
    format!(
        "{coder}\n\
         Goal: {goal}\n\
         Write the file {target} so this test passes. The test is sealed: do not change it.\n\
         FILE: {path}\n```{fence}\n{test}```\n{again}\
         Answer with one line `FILE: {target}` and then the whole file in one ```{fence} block.\n",
        coder = lang.coder(),
        fence = lang.fence(),
        path = sealed.path,
        test = sealed.text,
    )
}
