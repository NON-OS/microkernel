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
//! Refused when the `env=` words of its start header break the environment
//! rule (`process/core/start_env.rs`), or a word is not text (`argv_text.rs`).

use super::super::error::LoadError;
use crate::process::core::argv_text::text_words;
use crate::process::core::start_env::StartEnv;

pub(super) fn argv_of(
    args: &[u8],
) -> Result<Option<alloc::vec::Vec<alloc::string::String>>, LoadError> {
    let raw: alloc::vec::Vec<&[u8]> = args.split(|&b| b == 0).filter(|s| !s.is_empty()).collect();
    StartEnv::of_header(&raw).map_err(LoadError::StartEnv)?;
    let words = text_words(&raw).ok_or(LoadError::Args)?;
    Ok((!words.is_empty()).then_some(words))
}
