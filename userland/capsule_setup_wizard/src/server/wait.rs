//! How long the input wait may block, and the work due when it returns.
//!
//! A wait of 0 blocks until a key arrives. Setup waits less while it still
//! needs the keyboard, while the disk may yet load consent from an earlier
//! boot, and while the network step is listing the networks it hears.

use nonos_brand::screen::commits::RETRY_MS;

use crate::network;
use crate::state::Context;

use super::order::APPEARANCE;

/// How long to wait for input before asking for the keyboard again.
const GRAB_RETRY_MS: u64 = 100;

/*
 * How often setup asks again for the grabs it holds. The router lets a grab
 * go when its holder takes no event for a while or seems gone, and setup
 * learns nothing of it: its keys then go to a focus that does not exist yet.
 * Asking again for a grab already held changes nothing.
 */
pub const REGRAB_MS: u64 = 1_000;

/* Whether setup asks the router for its grabs on this pass. */
pub fn ask_grabs(held: bool, now_ms: u64, asked_ms: u64) -> bool {
    !held || now_ms.saturating_sub(asked_ms) >= REGRAB_MS
}

/// The longest a keep of the consent given again rests before it looks
/// whether its next round is due.
const KEEP_POLL_MS: u64 = 250;

/// How often to ask whether the disk has loaded consent from an earlier boot.
const RESTORE_RETRY_MS: u64 = 500;

/* How often the Qwen step asks again whether the disk has loaded. */
const DISK_RETRY_MS: u64 = 250;

/// How often the picture is asked for until the store has loaded.
const ART_RETRY_MS: u64 = 100;

/// How long the keys rest on a wallpaper before it is read: longer than a
/// held key takes to repeat, so running down the list reads none.
const PREVIEW_REST_MS: u64 = 60;

pub fn wait_ms(ctx: &Context, held: bool) -> u64 {
    if !held {
        return GRAB_RETRY_MS;
    }
    let restore = (ctx.local_pending || ctx.store_late).then_some(RESTORE_RETRY_MS);
    let disk = ctx.qwen.pending.then_some(DISK_RETRY_MS);
    let picture = (ctx.step == APPEARANCE && ctx.previews.wanted(ctx.wall_sel).is_some())
        .then_some(PREVIEW_REST_MS);
    let art = ctx.art_due.then_some(ART_RETRY_MS);
    let commit = ctx.commits.owed().then_some(RETRY_MS);
    let now = nonos_libc::mk_uptime_ms().max(0) as u64;
    let keeping = ctx.keeping.as_ref().map(|s| s.due().saturating_sub(now).clamp(10, KEEP_POLL_MS));
    [restore, network::wait_ms(ctx), disk, picture, art, commit, keeping, Some(REGRAB_MS)]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(REGRAB_MS)
}

/// Do what is due. True when the screen should be drawn again.
pub fn tick(ctx: &mut Context) -> bool {
    let restored = ctx.local_pending && super::restore_poll::poll(ctx);
    let late = ctx.store_late && super::late::poll(ctx);
    let listed = network::poll(ctx);
    let disk = ctx.qwen.refresh();
    let art = crate::setup::art::read(ctx);
    let kept = super::ask::keep_tick(ctx);
    restored || late || listed || disk || art || kept || ctx.commits.owed()
}
