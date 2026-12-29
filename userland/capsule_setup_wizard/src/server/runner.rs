use alloc::vec;

use nonos_libc::{ipc_recv_from, mk_uptime_ms};

use nonos_brand::pictures::{preview, settled};

use crate::clients::input_router;
use crate::protocol::{parse_delivery, DELIVERY_LEN};
use crate::render::screens;
use crate::state::Context;

use super::order::{APPEARANCE, DONE};
use super::say::say;
use super::screen_said;
use super::step;

pub fn run(mut ctx: Context) -> ! {
    if input_router::subscribe(ctx.router_port, 1).is_err() {
        say(b"[SETUP] the input router refused the subscription\n");
    }
    /*
     * The boot splash holds the keyboard until it hands off, and it may not
     * have when setup first asks. Keys sent while nobody holds it go to focus,
     * and before the desktop exists there is no focus to take them, so setup
     * asks again until it holds the keyboard. The clicks are asked for the
     * same way, apart, so that setup has its keys whoever holds the pointer.
     */
    ctx.keyless.quiet.since_ms = mk_uptime_ms().max(0) as u64;
    let (mut keys, mut clicks) = (false, false);
    let mut asked = 0u64;
    let mut rid = 2u32;
    redraw(&mut ctx);
    let mut said = announce(ctx.step, u8::MAX);
    let mut rx = vec![0u8; DELIVERY_LEN.max(64)];
    loop {
        let now = mk_uptime_ms().max(0) as u64;
        if super::wait::ask_grabs(keys && clicks, now, asked) {
            asked = now;
            let held = input_router::grab_keyboard(ctx.router_port, rid).is_ok();
            rid = rid.wrapping_add(1).max(2);
            match (keys, held) {
                (false, true) => say(b"[SETUP] keyboard held\n"),
                (true, false) => say(b"[SETUP] keyboard no longer held; asking again\n"),
                _ => {}
            }
            keys = held;
            clicks = keys && input_router::grab_clicks(ctx.router_port, rid).is_ok();
            rid = rid.wrapping_add(1).max(2);
        }
        let wait = super::wait::wait_ms(&ctx, keys && clicks);
        let mut sender = 0u32;
        let n = ipc_recv_from(0, &mut rx[..], wait, &mut sender, None);
        let offered = ctx.keyless.offered;
        let looked = ctx.keyless.tick(mk_uptime_ms().max(0) as u64, crate::keyless::look);
        if looked && !offered {
            say(b"[SETUP] no key came; the keyboard on screen is offered\n");
        }
        if super::wait::tick(&mut ctx) || looked {
            redraw(&mut ctx);
        }
        if let Some(apps_off) = ctx.late_kept.take() {
            crate::keep::start_kept(apps_off, Some(ctx));
        }
        if n <= 0 {
            if ctx.step == APPEARANCE && ctx.previews.read_next(ctx.wall_sel, settled, preview) {
                redraw(&mut ctx);
            }
            continue;
        }
        let Some(ev) = parse_delivery(&rx[..n as usize]) else {
            continue;
        };
        // While the consent given again is being kept, keys change nothing.
        if ctx.keeping.is_some() {
            continue;
        }
        let Some(outcome) = super::press::outcome(&mut ctx, &ev) else {
            continue;
        };
        if super::ask::end_if_decided(&mut ctx, &outcome) {
            redraw(&mut ctx);
            continue;
        }
        let installing = screens::mode::keeps(&ctx);
        if ctx.step == super::order::MODE && installing && matches!(outcome, step::Outcome::Advance)
        {
            ctx.lock.forget();
        }
        ctx.step = ctx.navigation.apply(ctx.step, outcome, installing);
        if ctx.step >= DONE {
            ctx.lock.forget();
            let code = screens::mode::exit_code(&ctx);
            super::leave::leave(&ctx, code);
        }
        redraw(&mut ctx);
        said = announce(ctx.step, said);
    }
}

fn redraw(ctx: &mut Context) {
    screens::draw(ctx);
    crate::render::show::show(ctx, 9);
}

/* Say the screen now shown, once; `said` is the last one said. */
fn announce(step: u8, said: u8) -> u8 {
    if step != said {
        if let Some(line) = screen_said::line(step) {
            say(&line);
        }
    }
    step
}
