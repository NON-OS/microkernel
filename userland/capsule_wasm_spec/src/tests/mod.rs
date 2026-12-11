// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Host tests: each piece held to what run-spec-test.py does with the same
//! input, and the REPL driven against a stand-in that speaks the protocol of wasm3.

mod parse;
mod repl;
mod value;
mod verdict;
