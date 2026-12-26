use crate::server::order::{
    APPEARANCE, APPS, HOST, KEYBOARD, LOCAL_SOFTWARE, LOCK, MODE, NAME, NETWORK, PRIVACY, QWEN,
    REVIEW, ROUTE, TIME_ZONE,
};
use crate::server::step::{default_key, Outcome};
use crate::state::Context;

use super::{
    appearance, apps, host, keyboard, keyless, local_software, lock, mode, name, network, privacy,
    qwen, review, route, timezone,
};

pub fn draw(ctx: &Context) {
    match ctx.step {
        KEYBOARD => keyboard::draw(ctx),
        NAME => name::draw(ctx),
        TIME_ZONE => timezone::draw(ctx),
        MODE => mode::draw(ctx),
        NETWORK => network::draw(ctx),
        ROUTE => route::draw(ctx),
        PRIVACY => privacy::draw(ctx),
        APPEARANCE => appearance::draw(ctx),
        QWEN => qwen::draw(ctx),
        APPS => apps::draw(ctx),
        LOCAL_SOFTWARE => local_software::draw(ctx),
        HOST => host::draw(ctx),
        LOCK => lock::draw(ctx),
        REVIEW => review::draw(ctx),
        _ => crate::render::frame(ctx, b"Setup", b"", crate::render::chrome::PLAIN),
    }
    if ctx.keyless.offered && typed(ctx) {
        keyless::keyboard(ctx);
    }
}

/* The screen now shown takes a name, a host name or a passphrase. */
fn typed(ctx: &Context) -> bool {
    matches!(ctx.step, NAME | HOST | LOCK) || (ctx.step == NETWORK && ctx.net.typing)
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    match ctx.step {
        KEYBOARD => keyboard::on_key(ctx, code),
        NAME => name::on_key(ctx, code),
        TIME_ZONE => timezone::on_key(ctx, code),
        MODE => mode::on_key(ctx, code),
        NETWORK => crate::network::on_key(ctx, code),
        ROUTE => route::on_key(ctx, code),
        PRIVACY => privacy::on_key(ctx, code),
        APPEARANCE => appearance::on_key(ctx, code),
        QWEN => qwen::on_key(ctx, code),
        APPS => apps::on_key(ctx, code),
        LOCAL_SOFTWARE => local_software::on_key(ctx, code),
        HOST => host::on_key(ctx, code),
        LOCK => lock::on_key(ctx, code),
        REVIEW => review::on_key(ctx, code),
        _ => default_key(code),
    }
}
