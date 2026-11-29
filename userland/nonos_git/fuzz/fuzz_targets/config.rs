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

//! A git config file, as read from a repository or a home directory: the
//! strict reader never panics, a value it reads back is the one written,
//! and setting a value twice is setting it once.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::{config_entries, config_get, config_set};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else { return };
    // The last line is the value to set; the rest is the file.
    let (file, value) = text.rsplit_once('\n').unwrap_or((text, "v"));
    let Ok(entries) = config_entries(file) else { return };
    for e in &entries {
        assert!(e.line >= 1 && e.line <= file.split('\n').count());
    }
    if let Ok(once) = config_set(file, "user", "name", value) {
        let got = config_get(&once, "user", "name").expect("a written file reads");
        assert_eq!(got.and_then(|e| e.value).as_deref(), Some(value), "{once:?}");
        assert_eq!(config_set(&once, "user", "name", value).as_ref(), Ok(&once));
    }
});
