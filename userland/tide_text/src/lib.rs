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
//! Text for the Tide engine, whose ABI speaks tokens: a GGUF file
//! byte-level BPE tokenizer and chat template, so a host can turn a
//! conversation into a request tokens and its tokens back into text,
//! token for token as llama.cpp does.

#![no_std]

extern crate alloc;

mod bpe;
mod bytes;
pub mod chat;
mod marked;
pub mod pre;
mod pre_ds;
mod pre_ds3;
mod pre_ds_classes;
mod pre_gpt2;
mod pre_kimi;
mod pre_name;
mod special;
mod tokenizer;
mod unicode;
mod vocab;
mod vocab_merges;

pub use chat::{Message, Template};
pub use tokenizer::Tokenizer;
pub use unicode::{is_letter, is_number, is_space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextError {
    /// A tokenizer or template the crate does not know.
    Unknown,
    /// The tokenizer of the file is not well formed.
    Malformed,
}
