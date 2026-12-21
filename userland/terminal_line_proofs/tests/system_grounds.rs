// NONOS Operating System (AGPL-3.0-or-later)
//! The System theme's inks, and the colours programs name under it, clear
//! 4.5:1 on the body and on both command block grounds, in every scheme the
//! desktop offers: a program's output sits on a block, not on the body.

use nonos_toolkit::theme::contrast::{at_least, BODY};
use nonos_toolkit::theme::{from_theme, Theme, SCHEMES};
use terminal_line_proofs::shade::text_grounds;
use terminal_line_proofs::theme::system::{ansi, theme};

#[test]
fn every_system_ink_reads_on_every_block_in_every_scheme() {
    let mut short = Vec::new();
    for (i, s) in SCHEMES.iter().enumerate() {
        let r = from_theme(&Theme::from_roles(s.bg, s.surface, s.accent, s.text, s.border));
        let (t, a) = (theme(&r), ansi(&r));
        let mut inks = vec![
            ("fg", t.fg),
            ("dim", t.dim),
            ("ok", t.ok),
            ("err", t.err),
            ("accent", t.accent),
            ("path", t.path),
        ];
        inks.extend((1..7).chain(9..16).map(|k| ("program colour", a[k])));
        for g in text_grounds(t.bg) {
            for &(name, ink) in &inks {
                if !at_least(ink, g, BODY) {
                    short.push(format!("scheme {i}: {name} {ink:#010X} on {g:#010X}"));
                }
            }
        }
    }
    assert!(short.is_empty(), "under 4.5:1: {short:#?}");
}
