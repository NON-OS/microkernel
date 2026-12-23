//! The network step on screen: "No network" first, then the Wi-Fi networks
//! heard, then lines saying what the selected row does.

use crate::network::NETS_MAX;
use crate::render;
use crate::render::chrome::Key;
use crate::render::widgets::rows::{self, Row};
use crate::render::widgets::{field, lines};
use crate::state::Context;

use super::network_lines;

const LIST: &[Key] = &[
    ("\u{2191}\u{2193}", "Choose"),
    ("S", "Look again"),
    ("Enter", "Next or join"),
    ("Esc", "Back"),
];
const TYPING: &[Key] = &[("Tab", "Show or hide"), ("Enter", "Join"), ("Esc", "Cancel")];

pub fn draw(ctx: &Context) {
    let y = if ctx.net.typing { passphrase(ctx) } else { networks(ctx) };
    let mut y = y + render::layout_of(ctx).gap;
    let cv = &mut render::canvas(ctx);
    network_lines::describe(ctx, &mut |text, how, color| {
        y = lines::say(cv, y, text, how, color);
    });
}

/// The networks heard, under the choice of none.
fn networks(ctx: &Context) -> u32 {
    render::frame(ctx, b"Network", b"Join Wi-Fi now, or stay offline.", LIST);
    let n = &ctx.net;
    let mut items = [Row::default(); 1 + NETS_MAX];
    items[0] = Row {
        name: b"No network",
        value: b"Default, private",
        help: b"Setup joins nothing, so nothing is sent over Wi-Fi.",
        ..Row::default()
    };
    for (slot, net) in items[1..].iter_mut().zip(n.nets[..n.count].iter()) {
        let (value, help): (&[u8], &[u8]) = if net.secured {
            (b"Secured", b"WPA2 or WPA3. Type its passphrase, then Enter joins.")
        } else {
            (b"Open", b"No passphrase and no encryption. This release cannot join it.")
        };
        *slot = Row { name: net.ssid(), value, help, ..Row::default() };
    }
    rows::list(&mut render::canvas(ctx), &items[..1 + n.count], n.sel as usize)
}

/// The passphrase of the selected network, in place of the list.
fn passphrase(ctx: &Context) -> u32 {
    let n = &ctx.net;
    let net = n.selected();
    let ssid = net.as_ref().map_or(&b""[..], |net| net.ssid());
    render::frame(ctx, b"Network", &[b"Type the passphrase of ", ssid, b"."].concat(), TYPING);
    let y = render::layout_of(ctx).body_y;
    let cv = &mut render::canvas(ctx);
    if n.show {
        field::draw(cv, y, &n.pass[..n.pass_len], "Passphrase")
    } else {
        field::hidden(cv, y, n.pass_len, "Passphrase")
    }
}
