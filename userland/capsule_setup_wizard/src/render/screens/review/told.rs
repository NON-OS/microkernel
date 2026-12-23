//! What finishing could not do, said once in amber before Enter goes on.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::super::{network_lines::why_not, unsaved};
use crate::render::canvas::Canvas;
use crate::render::ink::{latin1, Style};
use crate::render::theme::REFUSED;
use crate::render::widgets::lines::flow;
use crate::state::Context;

/// Every refusal of this finish; none until Enter has been pressed once.
pub fn lines(ctx: &Context) -> Vec<String> {
    let mut out = Vec::new();
    if !ctx.unsaved_told {
        return out;
    }
    let (mut first, mut rest) = ([0u8; 96], [0u8; 96]);
    let (a, b) = unsaved::said(ctx.unsaved, &mut first, &mut rest);
    if a > 0 {
        let more = if b > 0 { ", " } else { "" };
        let named = format!("{}{more}{}", latin1(&first[..a]), latin1(&rest[..b]));
        out.push(format!("{named}. {}", latin1(unsaved::THEN)));
    }
    if ctx.lock.failed {
        out.push(String::from(
            "The keyring did not take the lock screen passphrase. Enter goes on, and the desktop asks for one when it starts.",
        ));
    }
    let then = if a == 0 { " Enter goes on." } else { "" };
    if let Some(why) = ctx.net.unkept {
        let why = latin1(why_not(why));
        out.push(format!("The Wi-Fi network is for this boot only: {why}.{then}"));
    }
    // The saved network dropped to make room: named here and nowhere else.
    if let Some(gone) = ctx.net.dropped.as_ref() {
        out.push(format!("Forgot {} to make room for this network.{then}", latin1(gone.ssid())));
    }
    out
}

pub fn draw(cv: &mut Canvas, y: u32, told: &[String]) {
    let l = cv.l;
    let at = |y| (l.col_x, y);
    told.iter().fold(y + l.px(12), |y, line| flow(cv, at(y), l.col_w, line, Style::Hint, REFUSED));
}
