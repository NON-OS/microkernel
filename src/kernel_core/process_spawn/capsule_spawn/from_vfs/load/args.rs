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

//! A loaded capsule's arguments, NUL-separated, as the argv its process
//! holds from its first instruction (runner/install/admit.rs); None for none.
//! Refused with E2BIG past `ARGV_WORDS_MAX` words, which cargo answers with
//! an argument file, when the `env=` words of its start header break the
//! environment rule (`process/core/start_env.rs`), or a word is not text.

use super::super::error::LoadError;
use crate::process::core::argv_text::{split_words, text_words};
use crate::process::core::start_env::{EnvRefused, StartEnv};

pub(super) fn argv_of(
    args: &[u8],
) -> Result<Option<alloc::vec::Vec<alloc::string::String>>, LoadError> {
    let raw = split_words(args, false).ok_or(LoadError::StartEnv(EnvRefused::TooBig))?;
    StartEnv::of_header(&raw).map_err(LoadError::StartEnv)?;
    let words = text_words(&raw).ok_or(LoadError::Args)?;
    Ok((!words.is_empty()).then_some(words))
}
