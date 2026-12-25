// NONOS Operating System (AGPL-3.0-or-later)
//! `ps` in plain words: the four states a person is told, memory in MB,
//! the table at the usual width, and at the largest text size, in the
//! Terminal's own grid with the rail shut and open, every line inside the
//! width, every name whole and every process's state and memory shown.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;

use super::ps_rows::{lines, mb, state_said, Proc};
use crate::geometry::grid_size;
use crate::strip_boxes::serial;

/// The text sizes of the Terminal: Ctrl and + to the largest (dimensions.rs).
const LARGEST: u32 = 6;
/// Window widths from a narrow one to the Terminal's usual 960, and a
/// height that leaves the width alone.
const WIDTHS: [u32; 7] = [320, 400, 480, 512, 640, 800, 960];
const HIGH: u32 = 540;

fn text(l: &[u8]) -> &str {
    core::str::from_utf8(l).unwrap()
}

fn procs() -> Vec<Proc<'static>> {
    vec![
        Proc { pid: 1, name: b"init", state: 3, mem_kb: 1_536 },
        Proc { pid: 7, name: b"capsule_desktop_shell", state: 2, mem_kb: 48_230 },
        Proc { pid: 12, name: b"terminal", state: 1, mem_kb: 12_800 },
        Proc { pid: 31, name: b"capsule_filesystem", state: 4, mem_kb: 0 },
        Proc { pid: 44, name: b"build", state: 5, mem_kb: 3 },
    ]
}

/// Columns of the Terminal's grid in a window `w` pixels wide at `zoom`.
fn cols_at(w: u32, zoom: u32, rail_open: bool) -> usize {
    let _g = serial();
    set_scale(4);
    let mut px = vec![0u32; (w * HIGH) as usize];
    let fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: HIGH };
    grid_size(&fb, zoom, rail_open).0
}

#[test]
fn each_state_is_said_in_plain_words() {
    let said: Vec<&str> = (0..=7).map(|s| text(state_said(s))).collect();
    assert_eq!(
        said,
        ["running", "running", "running", "waiting", "stopped", "ended", "ended", "ended"]
    );
}

#[test]
fn memory_is_said_in_mb_with_one_decimal() {
    for (kb, said) in [
        (0, "0.0 MB"),
        (1, "0.1 MB"),
        (51, "0.1 MB"),
        (1_024, "1.0 MB"),
        (1_536, "1.5 MB"),
        (12_800, "12.5 MB"),
        (48_230, "47.1 MB"),
        (4 * 1024 * 1024, "4096.0 MB"),
    ] {
        assert_eq!(text(&mb(kb)), said, "{kb} KiB");
    }
}

#[test]
fn at_the_usual_width_it_is_a_table() {
    let got: Vec<String> = lines(&procs(), 80).iter().map(|l| text(l).to_owned()).collect();
    assert_eq!(
        got,
        [
            "name                   state     memory  pid",
            "init                   waiting   1.5 MB    1",
            "capsule_desktop_shell  running  47.1 MB    7",
            "terminal               running  12.5 MB   12",
            "capsule_filesystem     stopped   0.0 MB   31",
            "build                  ended     0.1 MB   44",
        ]
    );
}

/// Every line inside `cols`, every name whole in the order given, and each
/// process's state and memory said after its name.
fn readable(cols: usize) {
    let procs = procs();
    let out: Vec<String> = lines(&procs, cols).iter().map(|l| text(l).to_owned()).collect();
    for l in &out {
        assert!(l.len() <= cols, "{cols} columns: {l:?} is {} wide", l.len());
    }
    let all = out.join("\n");
    let mut from = 0;
    for p in &procs {
        let name = text(p.name);
        let joined: String = all[from..].replace('\n', "");
        assert!(joined.contains(name), "{cols} columns: {name} is not whole");
        let at = all[from..].find(&name[..name.len().min(cols)]).unwrap() + from;
        let after = &all[at..];
        for word in [text(state_said(p.state)), text(&mb(p.mem_kb)).trim()] {
            assert!(after.contains(word), "{cols} columns: {name} has no {word}");
        }
        from = at + 1;
    }
}

#[test]
fn at_the_largest_text_size_every_line_fits_and_says_it_all() {
    let table = lines(&procs(), usize::MAX)[0].len();
    let mut both = [false, false];
    for w in WIDTHS {
        for open in [false, true] {
            let cols = cols_at(w, LARGEST, open);
            readable(cols);
            let out = lines(&procs(), cols);
            let tabled = out[0].starts_with(b"name ");
            assert_eq!(tabled, table <= cols, "{w} wide, rail open {open}: {cols} columns");
            both[usize::from(tabled)] = true;
        }
    }
    assert_eq!(both, [true, true], "the largest text size shows both layouts");
    // The narrowest of those grids, and every width down to well below it.
    let narrowest = WIDTHS.iter().map(|&w| cols_at(w, LARGEST, true)).min().unwrap();
    assert_eq!(narrowest, 29);
    for cols in (12..=80).rev() {
        readable(cols);
    }
}

#[test]
fn a_name_wider_than_the_terminal_is_broken_not_cut() {
    let long = [Proc { pid: 9, name: b"a_very_long_capsule_name_indeed", state: 3, mem_kb: 2_048 }];
    let out = lines(&long, 12);
    assert_eq!(out[0], b"a_very_long_");
    assert_eq!(out[1], b"capsule_name");
    assert_eq!(out[2], b"_indeed");
    assert_eq!(out[3], b"  waiting");
    assert_eq!(out[4], b"  2.0 MB");
    assert_eq!(out[5], b"  pid 9");
}
