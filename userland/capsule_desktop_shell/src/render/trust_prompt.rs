// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of the trust prompt: the app name, what trusting its developer
//! key means, and the key id as the Marketplace card shows it, with Trust
//! and Not now, or, to stop trusting it, with Stop trusting and Keep. The id must be read whole, so while the panel cuts the body
//! Trust is held and a warning says so (whole_prompt.rs).

use super::prompt_buttons::{TRUST, UNTRUST};
use super::prompts::Words;
use crate::render::ui_font::valid_str;
use crate::state::trust_words::{body, title, CUT};
use crate::state::Context;

pub(super) fn words(ctx: &Context) -> Option<Words> {
    let ask = ctx.pending.trust_ask.as_ref()?;
    Some(Words {
        title: title(ask.revoke).into(),
        body: body(valid_str(&ask.name), &ask.key, ask.revoke),
        buttons: if ask.revoke { UNTRUST } else { TRUST },
        warn_cut: Some(CUT),
    })
}
