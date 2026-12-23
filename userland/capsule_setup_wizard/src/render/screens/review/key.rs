//! ENTER on the review screen applies the answers.

use crate::server::step::{review_key, Outcome};
use crate::state::Context;

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    let outcome = review_key(code);
    // Left for another step, what this finish refused is no longer the case.
    if matches!(outcome, Outcome::Edit(_) | Outcome::Back) {
        ctx.unsaved_told = false;
    }
    if matches!(outcome, Outcome::Advance) {
        /*
         * Answers the settings service refused, a network not remembered and
         * a saved one dropped to make room are named before setup goes on,
         * once: the second Enter asks again and goes on either way.
         */
        super::super::commit::commit(ctx);
        let network = ctx.net.dropped.is_some() || ctx.net.unkept.is_some();
        if (ctx.unsaved != 0 || network || ctx.lock.failed) && !ctx.unsaved_told {
            ctx.unsaved_told = true;
            return Outcome::Stay;
        }
        return Outcome::Advance;
    }
    outcome
}
