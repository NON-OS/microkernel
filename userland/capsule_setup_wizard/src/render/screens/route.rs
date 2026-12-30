//! Which network the traffic leaves of the machine through by default: the
//! browser starts on it and Qwen downloads take it. Each row says plainly
//! what it hides and what it costs; the mixnet is first and the default.

#[cfg(feature = "direct-route")]
use nonos_policy_proto::route::DIRECT;
use nonos_policy_proto::route::{NYM, TOR};

use crate::render;
use crate::render::chrome;
use crate::render::theme::HINT;
use crate::render::widgets::lines;
use crate::render::widgets::rows::{self, Row};
use crate::server::step::{default_key, list_nav, Outcome};
use crate::state::Context;

/// The rows offered: Direct only in a development or lab build, the one kind
/// that carries it (nonos_route_choice direct-route).
const ROUTES: &[Row] = &[
    Row {
        name: b"Nym mixnet",
        value: b"Default",
        help: b"Hides who you talk to, even from someone watching the whole internet: every packet is mixed and delayed on its way. Pages load slowly.",
        about: b"",
        shut: false,
    },
    Row {
        name: b"Tor",
        value: b"Faster",
        help: b"Three relays. Sites never see the address of this computer. Someone watching both ends at once could match the traffic.",
        about: b"",
        shut: false,
    },
    #[cfg(feature = "direct-route")]
    Row {
        name: b"Direct",
        value: b"No anonymity",
        help: b"The fastest, and nothing hides you: every site and your own network see the address of this computer.",
        about: b"",
        shut: false,
    },
];

const AFTER: &[&[u8]] = &[
    b"The browser and the Terminal use it. A route that fails never falls back to another.",
    b"The browser can switch for one page, and Settings changes this later.",
    b"App installs and Qwen models download over Tor whatever you choose here.",
    REACH,
];

/// What each route reaches: a .onion name only over Tor, as a Linux
/// program's stream is refused on Nym (capsule_linux routed/onion.rs).
pub const REACH: &[u8] =
    b"Tor reaches .onion names too; Nym reaches none, so a SimpleX server on .onion needs Tor.";

/// The route the row stands for, as nonos_policy_proto::route has it. A
/// row past the ones offered is the default, the mixnet.
pub fn route(sel: u8) -> u8 {
    match sel {
        1 => TOR,
        #[cfg(feature = "direct-route")]
        2 => DIRECT,
        _ => NYM,
    }
}

pub fn draw(ctx: &Context) {
    render::frame(
        ctx,
        b"Network route",
        b"How does your traffic leave this computer?",
        chrome::LIST,
    );
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let y = rows::choice(cv, ROUTES, ctx.route_sel as usize);
    lines::hints(cv, y + l.gap, AFTER, HINT);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    if let Some(o) = list_nav(&mut ctx.route_sel, ROUTES.len() as u8, code) {
        return o;
    }
    default_key(code)
}
