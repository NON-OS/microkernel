// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The review prompt: the words the market will sign, read whole before
//! Post can be clicked.

use super::prompt_buttons::REVIEW;
use super::prompts::Words;
use crate::render::ui_font::valid_str;
use crate::state::review_words::{body, CUT, TITLE};
use crate::state::Context;

pub(super) fn words(ctx: &Context) -> Option<Words> {
    let ask = ctx.pending.review_ask.as_ref()?;
    Some(Words {
        title: TITLE.into(),
        body: body(valid_str(&ask.listing), ask.stars, valid_str(&ask.text)),
        buttons: REVIEW,
        warn_cut: Some(CUT),
    })
}
