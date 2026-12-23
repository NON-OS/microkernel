use alloc::vec;

use nonos_libc::{ipc_recv_from, mk_exit, INPUT_KIND_KEY_DOWN};

use nonos_brand::pictures::{preview, settled};

use crate::clients::{compositor, input_router};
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
     * asks again until it holds the keyboard.
     */
    let mut held = false;
    let mut rid = 2u32;
    redraw(&mut ctx);
    let mut said = announce(ctx.step, u8::MAX);
    let mut rx = vec![0u8; DELIVERY_LEN.max(64)];
    loop {
        if !held {
            held = input_router::grab_keyboard(ctx.router_port, rid).is_ok();
            rid = rid.wrapping_add(1).max(2);
            if held {
                say(b"[SETUP] keyboard held\n");
            }
        }
        let wait = super::wait::wait_ms(&ctx, held);
        let mut sender = 0u32;
        let n = ipc_recv_from(0, &mut rx[..], wait, &mut sender, None);
        if super::wait::tick(&mut ctx) {
            redraw(&mut ctx);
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
        if ev.kind != INPUT_KIND_KEY_DOWN {
            continue;
        }
        let outcome = screens::on_key(&mut ctx, ev.code);
        super::ask::end_if_decided(&ctx, &outcome);
        let installing = screens::mode::keeps(&ctx);
        if ctx.step == super::order::MODE && installing && matches!(outcome, step::Outcome::Advance)
        {
            ctx.lock.forget();
        }
        ctx.step = ctx.navigation.apply(ctx.step, outcome, installing);
        if ctx.step >= DONE {
            ctx.lock.forget();
            let _ = compositor::push_scene_remove(ctx.compositor_port, 3);
            mk_exit(screens::mode::exit_code(&ctx));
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
