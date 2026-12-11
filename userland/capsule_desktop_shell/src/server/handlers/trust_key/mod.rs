// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! ASK_TRUST_KEY: the Marketplace asks the person to trust a developer key,
//! and on a click on Trust the shell hands the key to the market.
//! ASK_UNTRUST_KEY: the same prompt, to stop trusting a key.

mod answer;
mod ask;
mod market;

pub(crate) use answer::{click, key};
pub use ask::handle;
