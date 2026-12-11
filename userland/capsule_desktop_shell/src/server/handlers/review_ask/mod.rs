// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! OP_ASK_REVIEW: the review prompt, raised by the Marketplace and answered
//! by a click of the person.

mod answer;
mod ask;

pub(crate) use answer::{click, key};
pub use ask::handle;
