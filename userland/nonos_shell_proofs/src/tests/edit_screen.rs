// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What the person sees: the prompt, the line, its colours, the cursor's
//! place, wrapping, resizing, output above the line, detaching and the
//! encoding probe; and that nothing the editor writes is a byte a terminal
//! would act on unasked.

use crate::edit_kit::{prompt, Term};
use crate::screen::Screen;
use nonos_shell::edit::style::{sgr, Colour, Style};
use nonos_shell::edit::{Attest, Caps, Editor, Event, Prompt};

fn term(cols: u16) -> Term {
    let mut t = Term::new(cols, 24);
    t.read();
    t
}

/// The editor wrote nothing a terminal would act on but what it meant.
fn clean(t: &Term) {
    assert!(t.screen.stray.is_empty(), "stray: {:?}", t.screen.stray);
}

#[test]
fn the_prompt_is_two_lines() {
    let t = term(80);
    assert_eq!(t.shown(), ["╭─ user@nonos  ~/src", "╰─Ø"]);
    assert_eq!(t.screen.cursor(), (1, 4));
    clean(&t);
}

#[test]
fn the_prompt_says_failure_attestation_jobs_and_root() {
    let mut t = Term::new(80, 24);
    t.ed.set_prompt(Prompt {
        status: 2,
        attest: Attest::Verified,
        jobs: 1,
        root: true,
        ..prompt()
    });
    t.read();
    assert_eq!(t.shown(), ["╭─ user@nonos  ~/src  ✓ attested  jobs 1  exit 2", "╰─#"]);
    let mut t = Term::new(80, 24);
    t.ed.set_prompt(Prompt { status: 130, attest: Attest::Unverified, ..prompt() });
    t.read();
    assert_eq!(t.shown()[0], "╭─ user@nonos  ~/src  ✗ not attested  exit 130");
}

#[test]
fn the_prompt_in_ascii() {
    let mut t = Term::new(80, 24);
    let caps = Caps { utf8: false, colour: Colour::Mono, cols: 80, rows: 24 };
    t.ed = Editor::new(caps);
    t.ed.set_prompt(Prompt { attest: Attest::Verified, status: 1, ..prompt() });
    t.read();
    assert_eq!(t.shown(), [".- user@nonos  ~/src  ok attested  exit 1", "'-$"]);
    t.typed("echo é");
    assert_eq!(t.shown()[1], "'-$ echo ?");
    assert!(t.wrote.is_ascii(), "nothing but ASCII reaches a terminal without UTF-8");
    clean(&t);
}

#[test]
fn a_long_directory_gives_up_its_start() {
    let mut t = Term::new(40, 24);
    t.ed.set_prompt(Prompt {
        cwd: b"~/projects/nonos/userland/nonos_shell/src/edit".to_vec(),
        status: 1,
        ..prompt()
    });
    t.read();
    let first = &t.shown()[0];
    assert!(first.starts_with("╭─ user@nonos  …"), "{first}");
    assert!(first.ends_with("src/edit  exit 1"), "{first}");
    assert!(first.chars().count() <= 40, "{first}");
}

#[test]
fn the_cursor_stands_where_the_line_says() {
    let mut t = term(80);
    t.typed("echo hello").typed("\x1b[D\x1b[D\x1b[D");
    assert_eq!(t.screen.cursor(), (1, 4 + 7));
    assert_eq!(t.at_cursor().trim_end(), "llo");
}

#[test]
fn a_long_line_wraps_and_the_cursor_follows() {
    let mut t = term(20);
    t.typed("echo 0123456789abcdefghijklmnop");
    assert_eq!(t.shown(), ["╭─ user@nonos  ~/src", "╰─Ø echo 0123456789a", "bcdefghijklmnop"]);
    assert_eq!(t.screen.cursor(), (2, 15));
    t.typed("\x01");
    assert_eq!(t.screen.cursor(), (1, 4));
    clean(&t);
}

#[test]
fn a_line_filling_the_row_exactly_puts_the_cursor_on_the_next() {
    let mut t = term(20);
    t.typed("echo 0123456789a");
    assert_eq!(t.screen.cursor(), (2, 0));
    t.typed("b");
    assert_eq!(t.shown()[2], "b");
    assert_eq!(t.screen.cursor(), (2, 1));
    clean(&t);
}

#[test]
fn wide_characters_wrap_whole() {
    let mut t = term(12);
    // Nine cells of lead and `echo `, two for 漢: 字 would end past the
    // twelfth cell, so it starts the next row.
    t.typed("echo 漢字漢字");
    assert_eq!(t.shown()[1], "╰─Ø echo 漢");
    assert_eq!(t.shown()[2], "字漢字");
    assert_eq!(t.screen.cursor(), (2, 6));
}

/// The editor's own idea of where its area starts is where the terminal
/// shows the prompt.
fn area_found(t: &Term) {
    let below = t.ed.area_row().expect("an area is drawn");
    assert!(t.screen.row >= below, "cursor above the area");
    let top = t.screen.row - below;
    assert!(t.screen.text(top).starts_with('╭'), "{:?}", t.screen.shown());
}

#[test]
fn a_wide_character_on_a_one_column_terminal_is_one_cell() {
    // Two cells fit on no row of one: the character is drawn as `?`, one
    // cell, so the editor counts the rows the terminal shows.
    let mut t = term(1);
    t.typed("漢字漢");
    area_found(&t);
    clean(&t);
    let rows = t.shown();
    assert_eq!(rows.iter().filter(|r| r.as_str() == "?").count(), 3, "{rows:?}");
    assert!(!rows.iter().any(|r| r.contains('漢') || r.contains('字')), "{rows:?}");
}

#[test]
fn an_escape_wider_than_the_row_is_one_cell() {
    // `<U+202E>` takes eight cells; on a row of five it is drawn as `?`.
    let mut t = term(5);
    t.send(b"a\xe2\x80\xaeb");
    area_found(&t);
    clean(&t);
    // The same escape on a row it fits is drawn whole.
    let mut wide = term(20);
    wide.send(b"a\xe2\x80\xaeb");
    assert!(wide.shown().iter().any(|l| l.contains("<U+202E>")), "{:?}", wide.shown());
}

#[test]
fn a_menu_on_a_short_screen_leaves_the_cursor_on_the_line() {
    // Under the line goes only what the screen can hold below the cursor,
    // so the cursor always gets back up to the line it belongs on.
    for rows in 1..=4u16 {
        let mut t = Term::new(40, rows);
        t.read();
        t.typed("c\t\t");
        area_found(&t);
        clean(&t);
        assert!(t.screen.row >= t.screen.top, "cursor off the screen at {rows} rows");
        assert!(t.at_cursor().is_empty(), "cursor not at the line's end: {:?}", t.shown());
        // The menu still answers its keys when it could not be drawn.
        t.typed("\x1b");
        area_found(&t);
    }
}

#[test]
fn the_rest_of_the_line_after_the_cursor_fits_below_it() {
    // A line longer than the screen, the cursor moved back into it: the
    // part after the cursor is cut at the screen's foot, so the cursor can
    // be brought back to where it stands.
    for rows in 1..=3u16 {
        for cols in [1u16, 2, 5] {
            let mut t = Term::new(cols, rows);
            t.read();
            t.typed("echo \"a long line, longer than the screen\"");
            t.send(b"\x01");
            area_found(&t);
            t.send(b"\x1bf\x1bf");
            area_found(&t);
            clean(&t);
        }
    }
}

#[test]
fn at_every_width_the_area_is_where_the_editor_counts_it() {
    for cols in 1..=24 {
        let mut t = term(cols);
        t.typed("echo 漢字 é\u{301} ");
        t.send(b"\xe2\x80\xae x");
        area_found(&t);
        clean(&t);
    }
}

#[test]
fn a_command_line_over_several_lines_is_drawn_with_its_leads() {
    let mut t = term(80);
    t.typed("if true\rthen echo y");
    assert_eq!(t.shown(), ["╭─ user@nonos  ~/src", "╰─Ø if true", "  · then echo y"]);
    assert_eq!(t.screen.cursor(), (2, 15));
}

#[test]
fn every_redraw_leaves_one_prompt() {
    let mut t = term(30);
    for c in "echo a long line that wraps over rows".chars() {
        t.typed(&c.to_string());
    }
    for _ in 0..20 {
        t.typed("\x7f");
    }
    t.typed("\x01\x05");
    let shown = t.shown();
    assert_eq!(shown.iter().filter(|l| l.starts_with("╭─")).count(), 1, "{shown:?}");
    assert_eq!(shown.len(), 2, "{shown:?}");
    clean(&t);
}

#[test]
fn controls_and_bidi_characters_are_shown_escaped_never_sent() {
    let mut t = term(80);
    t.send(b"\x1b[200~echo \x1b]0;pwn\x07 \xe2\x80\xae evil \xc2\x9b\x1b[201~");
    let line = &t.shown()[1];
    assert_eq!(line, "╰─Ø echo ^[]0;pwn^G <U+202E> evil <U+009B>");
    clean(&t);
}

#[test]
fn a_prompt_field_cannot_write_to_the_terminal() {
    let mut t = Term::new(80, 24);
    t.ed.set_prompt(Prompt {
        host: b"h\x1b[2Jx".to_vec(),
        cwd: b"/tmp/\x07\xff".to_vec(),
        ..prompt()
    });
    t.read();
    assert_eq!(t.shown()[0], "╭─ user@h^[[2Jx  /tmp/^G�");
    clean(&t);
}

#[test]
fn colours_follow_the_line() {
    let mut t = term(80);
    t.typed("echo 'q' $HOME -n | grep x > notes.txt; nosuch");
    let row = 1;
    let style_at = |t: &Term, col: usize| t.screen.styles[t.screen.top + row][col].clone();
    let code = |s: Style| {
        let b = sgr(s, Colour::Rgb);
        String::from_utf8_lossy(&b[2..b.len() - 1]).into_owned()
    };
    let lead = 4;
    assert_eq!(style_at(&t, lead), code(Style::Command), "echo");
    assert_eq!(style_at(&t, lead + 5), code(Style::Quoted), "'q'");
    assert_eq!(style_at(&t, lead + 9), code(Style::Var), "$HOME");
    assert_eq!(style_at(&t, lead + 15), code(Style::Flag), "-n");
    assert_eq!(style_at(&t, lead + 18), code(Style::Operator), "|");
    assert_eq!(style_at(&t, lead + 20), code(Style::Command), "grep after |");
    assert_eq!(style_at(&t, lead + 27), code(Style::Redirect), ">");
    assert_eq!(style_at(&t, lead + 29), code(Style::Path), "notes.txt exists");
    assert_eq!(style_at(&t, lead + 40), code(Style::Unknown), "nosuch");
}

#[test]
fn a_filter_at_a_commands_start_is_unknown() {
    let mut t = term(80);
    t.typed("grep x");
    let b = sgr(Style::Unknown, Colour::Rgb);
    assert_eq!(t.screen.styles[t.screen.top + 1][4], String::from_utf8_lossy(&b[2..b.len() - 1]));
}

#[test]
fn a_resize_draws_the_line_again_at_the_new_width() {
    let mut t = term(40);
    t.typed("echo 0123456789abcdefghijklmnopqrstuvwxyz");
    t.resize(20, 24);
    let shown = t.shown();
    let at = shown.iter().position(|l| l.starts_with("╰─Ø echo 0123456789a")).expect("redrawn");
    assert_eq!(&shown[at + 1..], ["bcdefghijklmnopqrstu", "vwxyz"]);
    assert_eq!(t.screen.cursor().1, 5);
}

#[test]
fn output_above_the_line_keeps_the_line() {
    let mut t = term(80);
    t.typed("echo half");
    t.above(b"job 1 done\r\n");
    assert_eq!(t.shown(), ["job 1 done", "╭─ user@nonos  ~/src", "╰─Ø echo half"]);
    t.above(b"no newline");
    assert_eq!(t.shown()[1], "no newline");
    assert_eq!(t.ed.line(), b"echo half");
}

#[test]
fn detached_nothing_is_drawn_and_attached_all_comes_back() {
    let mut t = term(80);
    t.typed("echo kept").typed("\x1b[D\x1b[D");
    t.ed.detach();
    let before = t.wrote.len();
    t.above(b"while away\r\n");
    t.typed("x");
    assert_eq!(t.wrote.len(), before, "nothing written while detached");
    let mut out = Vec::new();
    t.ed.attach(60, 20, &t.cat, &mut out);
    t.screen.feed(&out);
    let shown = t.shown();
    assert!(shown.contains(&"while away".to_string()), "{shown:?}");
    assert!(shown.last().is_some_and(|l| l == "╰─Ø echo kexpt"), "{shown:?}");
    assert_eq!(t.ed.line(), b"echo kexpt");
}

#[test]
fn output_held_while_away_is_bounded() {
    use nonos_shell::edit::editor::MAX_HELD;
    let mut t = term(80);
    t.ed.detach();
    for _ in 0..(MAX_HELD / 1000 + 10) {
        t.above(&[b'y'; 1000]);
    }
    let mut out = Vec::new();
    t.ed.attach(80, 24, &t.cat, &mut out);
    assert!(out.len() < MAX_HELD + 4096);
    let said = b"[earlier output dropped while away]";
    let at = out.windows(said.len()).position(|w| w == said).expect("said once");
    assert!(
        out[..at].iter().all(|b| b.is_ascii() && !b.is_ascii_alphanumeric() || b"AJ1".contains(b)),
        "only the area's clearing before it"
    );
    assert_eq!(out.windows(said.len()).filter(|w| *w == said).count(), 1);
}

#[test]
fn output_that_did_not_end_its_line_is_marked() {
    let mut t = Term::new(20, 24);
    t.screen.feed(b"partial");
    t.read();
    assert_eq!(t.shown(), ["partial%", "╭─ user@nonos  ~/src", "╰─Ø"]);
    let mut t = Term::new(20, 24);
    t.read();
    assert_eq!(t.shown(), ["╭─ user@nonos  ~/src", "╰─Ø"], "no mark after a whole line");
}

#[test]
fn ctrl_l_clears_the_screen_and_keeps_the_line() {
    let mut t = term(80);
    t.screen.feed(b"");
    t.typed("echo x\x0c");
    assert_eq!(t.shown(), ["╭─ user@nonos  ~/src", "╰─Ø echo x"]);
}

#[test]
fn the_probe_reads_utf8_from_one_column_and_ascii_from_two() {
    for (reply, utf8) in [(&b"\x1b[3;2R"[..], true), (b"\x1b[3;3R", false)] {
        let mut ed = Editor::new(Caps { utf8: !utf8, ..Caps::default() });
        let cat = crate::edit_kit::Cat::usual();
        let mut out = Vec::new();
        ed.probe_encoding(0, &mut out);
        assert!(out.ends_with(b"\x1b[6n"));
        let ev = ed.feed(reply, 1, &cat, &mut out);
        assert_eq!(ev, [Event::Probed { utf8 }]);
        assert_eq!(ed.caps().utf8, utf8);
    }
}

#[test]
fn an_unanswered_probe_settles_on_ascii() {
    use nonos_shell::edit::editor::PROBE_WAIT_MS;
    let mut ed = Editor::new(Caps { utf8: true, ..Caps::default() });
    let cat = crate::edit_kit::Cat::usual();
    let mut out = Vec::new();
    ed.probe_encoding(0, &mut out);
    assert!(ed.tick(PROBE_WAIT_MS - 1, &cat, &mut out).is_empty());
    assert_eq!(ed.tick(PROBE_WAIT_MS, &cat, &mut out), [Event::Probed { utf8: false }]);
    assert!(!ed.caps().utf8);
}

#[test]
fn a_cursor_report_nobody_asked_for_is_dropped_not_typed() {
    let mut t = term(80);
    t.typed("a").send(b"\x1b[5;2R").typed("b");
    assert_eq!(t.ed.line(), b"ab");
    assert!(t.events.is_empty());
    // A late answer to a probe already settled is dropped too.
    let mut ed = Editor::new(Caps::default());
    let cat = crate::edit_kit::Cat::usual();
    let mut out = Vec::new();
    ed.probe_encoding(0, &mut out);
    ed.tick(10_000, &cat, &mut out);
    assert!(ed.feed(b"\x1b[1;2R", 10_001, &cat, &mut out).is_empty());
}

#[test]
fn every_byte_written_draws_on_a_terminal_model() {
    // A long session of every kind of key, checked byte for byte.
    let mut t = term(32);
    for l in ["echo one", "hash notes.txt", "echo 'two words'"] {
        t.typed(l).typed("\r");
        t.lines();
        t.read();
    }
    t.typed("ec\t\t\t\x1b[Z\x07ho \x12two\x1b[C x\x17\x19\x1f\x1b/\x1b.\x0b\x15\t\x1b\r");
    t.resize(17, 10).typed("ééé 漢字 \x16\x01\r");
    clean(&t);
    let _ = Screen::new(1, 1);
}
