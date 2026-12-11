//! ENTER on the review screen applies the answers.

use crate::server::step::{review_key, Outcome};
use crate::state::Context;

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    let outcome = review_key(code);
    if matches!(outcome, Outcome::Edit(_)) {
        ctx.unsaved_told = false;
    }
    if matches!(outcome, Outcome::Advance) {
        /*
         * Answers the settings service refused, and a saved network dropped
         * to make room, are named before setup goes on, once: the second
         * Enter asks again and goes on either way.
         */
        super::super::commit::commit(ctx);
        if (ctx.unsaved != 0 || ctx.net.dropped.is_some() || ctx.lock.failed) && !ctx.unsaved_told {
            ctx.unsaved_told = true;
            return Outcome::Stay;
        }
        return Outcome::Advance;
    }
    outcome
}
