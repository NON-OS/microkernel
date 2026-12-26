//! The answers in groups, a hairline between one group and the next: the key
//! that edits each, its name, and the answer.

use alloc::string::String;

use crate::render::canvas::Canvas;
use crate::render::ink::{put, Style};
use crate::render::theme::{ACCENT, FG, HINT, RULE};
use crate::render::widgets::lines::flow;
use nonos_brand::screen::spots::{key_named, Press};

pub struct Answer {
    key: &'static str,
    name: &'static str,
    value: String,
    means: String,
}

impl Answer {
    /// An answer the digit `key` opens the screen of.
    pub fn edit(key: &'static str, name: &'static str, value: String) -> Self {
        Self { key, name, value, means: String::new() }
    }

    pub fn said(name: &'static str, value: String) -> Self {
        Self::edit("", name, value)
    }

    pub fn means(self, means: String) -> Self {
        Self { means, ..self }
    }
}

pub struct Table {
    /// Closer rows, to leave room for what has to be said under them.
    pub close: bool,
}

impl Table {
    /// Draw the groups from the top of the content; returns the y below.
    pub fn draw(&self, cv: &mut Canvas, groups: &[&[Answer]]) -> u32 {
        let l = cv.l;
        let (more, gap) = if self.close { (0, l.px(5)) } else { (l.px(6), l.px(11)) };
        let (name_x, value_x) = (l.col_x + l.px(40), l.col_x + l.px(290));
        let room = l.col_x + l.col_w - value_x;
        let mut y = l.body_y;
        for (i, group) in groups.iter().enumerate() {
            if i > 0 {
                cv.fill(l.col_x, y + gap, l.col_w, l.hair, RULE);
                y += 2 * gap + l.hair;
            }
            for a in *group {
                let from = y;
                put(cv, l.col_x, y, a.key, Style::Strong, ACCENT);
                put(cv, name_x, y, a.name, Style::Body, HINT);
                y = flow(cv, (value_x, y), room, &a.value, Style::Body, FG);
                if !a.means.is_empty() {
                    y = flow(cv, (value_x, y), room, &a.means, Style::Hint, HINT);
                }
                if let Some(key) = key_named(a.key) {
                    let reach = l.reach;
                    let at = (l.col_x.saturating_sub(reach), from, l.col_w + 2 * reach, y - from);
                    cv.spot(at, Press::Key(key));
                }
                y += more;
            }
        }
        y
    }
}
