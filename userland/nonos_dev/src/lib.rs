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

//! What `nonos dev` holds an app a person builds on this machine to: its
//! manifest (`app.manifest` in the app folder), which names the app, its
//! language, what it needs and what it may ask for, each capability in the
//! plain words a person reads it in (words.rs), read into the capability
//! bits the kernel grants (manifest.rs). A needed capability is granted at
//! start; one it may ask for is granted only when the person grants it at
//! the console. Anything the manifest does not say whole is refused, with
//! its line and why.

#![no_std]

extern crate alloc;

mod ask;
mod build;
mod check;
pub mod grant;
mod kept;
mod lang;
pub mod layout;
mod local;
mod manifest;
mod receipt;
mod recipe;
mod recipe_file;
mod refused;
mod scaffold;
mod start;
mod tar;
mod template;
mod tree;
mod words;

pub use ask::{ask, NotAsked};
pub use build::{
    built_here, is_source, no_toolchain, not_built_here, script, SOURCES_MAX, TARGET,
    TOOLCHAIN_BIN, WORK,
};
pub use check::{check_build, manifest_line, misnamed, too_large, Checked};
pub use kept::{judge, NotKept, NO_LOCAL_SIGN};
pub use lang::Language;
pub use local::{beyond_local, local_tag, tag_bits, LOCAL_CEILING};
pub use manifest::{parse, Manifest, MAX_MANIFEST, NAME_MAX};
pub use receipt::{built_receipt, receipt, Made, KIND_LOCAL};
pub use recipe::{Recipe, Unwritten, MAX_TEXT, RECIPE_DOMAIN};
pub use recipe_file::{recipe_of, recipe_text};
pub use refused::{Refused, Why};
pub use scaffold::scaffold;
pub use start::{run_refused, start_blob, ARGV_MAX, WORDS_MAX};
pub use tar::{tar, TarRefused};
pub use template::{template, Files, PLACEHOLDER};
pub use tree::{over, SEAL_DOMAIN, TREE_DOMAIN};
pub use words::{bits_of, word_of, WORDS};
