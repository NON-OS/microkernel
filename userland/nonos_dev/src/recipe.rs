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

//! The recipe a build ran, and its digest for the receipt build link
//! (abi/receipt_chain.toml, `links.build.recipe_digest`). The recipe is how
//! the toolchain was asked to build: the program it ran, its arguments in
//! order, and its environment. The toolchain itself has its own digest beside
//! it, so the recipe names no toolchain bytes.
//!
//! The digest is BLAKE3 over the recipe domain of the chain, then the arguments,
//! then the environment sorted by name, each as the chain writes a text
//! (u16 length, then UTF-8) behind a u16 count. Sorted, the same environment
//! given in another order is the same recipe.

use alloc::string::String;
use alloc::vec::Vec;

use crate::lang::Language;

/// The recipe domain of the receipt chain (abi/receipt_chain.toml, `chain.recipe`).
pub const RECIPE_DOMAIN: &[u8] = b"NONOS.receipt.recipe.v1";
/// The longest text the chain carries (abi/receipt_chain.toml, `limits.max_text`).
pub const MAX_TEXT: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// The program and its arguments, in the order they were given.
    pub argv: Vec<String>,
    /// The environment, each a name and its value.
    pub env: Vec<(String, String)>,
}

/// Why a recipe has no digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwritten {
    /// A text longer than the chain carries.
    LongText,
    /// More texts than a u16 counts.
    TooMany,
    /// An environment name holding `=`, which would read as another pair.
    NameWithEquals,
}

impl Recipe {
    /// What `nonos dev build` runs for `language`, in the folder of the app, inside
    /// that the toolchain image of the language: the program `name` is built to.
    pub fn for_language(language: Language, name: &str) -> Recipe {
        let words: &[&str] = match language {
            Language::Rust => &["cargo", "build", "--release", "--offline"],
            Language::C => &["cc", "-O2", "-o", name, "main.c"],
            Language::Go => &["go", "build", "-trimpath", "-o", name, "."],
            Language::Python => &["python3", "-m", "py_compile", "main.py"],
        };
        let env = match language {
            // No module is fetched: a build reaches no network.
            Language::Go => [("CGO_ENABLED", "0"), ("GOPROXY", "off")].as_slice(),
            Language::Rust | Language::C | Language::Python => [].as_slice(),
        };
        Recipe {
            argv: words.iter().map(|w| String::from(*w)).collect(),
            env: env.iter().map(|(k, v)| (String::from(*k), String::from(*v))).collect(),
        }
    }

    /// The bytes the digest is taken over, after the domain.
    pub fn encode(&self) -> Result<Vec<u8>, Unwritten> {
        if self.env.iter().any(|(k, _)| k.contains('=')) {
            return Err(Unwritten::NameWithEquals);
        }
        let mut env: Vec<String> =
            self.env.iter().map(|(k, v)| alloc::format!("{k}={v}")).collect();
        env.sort();
        let mut out = Vec::new();
        for list in [&self.argv, &env] {
            let count = u16::try_from(list.len()).map_err(|_| Unwritten::TooMany)?;
            out.extend_from_slice(&count.to_le_bytes());
            for text in list {
                if text.len() > MAX_TEXT {
                    return Err(Unwritten::LongText);
                }
                out.extend_from_slice(&(text.len() as u16).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
        }
        Ok(out)
    }

    /// The build link `recipe_digest`.
    pub fn digest(&self) -> Result<[u8; 32], Unwritten> {
        let mut h = blake3::Hasher::new();
        h.update(RECIPE_DOMAIN);
        h.update(&self.encode()?);
        Ok(*h.finalize().as_bytes())
    }
}
