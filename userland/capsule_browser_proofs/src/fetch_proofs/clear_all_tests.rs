// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! The Privacy rows of the browser's Settings page say in words what the
//! browser keeps of where it has been, and Clear all empties it: history
//! as Clear history now takes it, the cookies of every site on every
//! network, the download list and each save still waiting to be written,
//! its bytes wiped. It says what went, by how much, and
//! that bookmarks, settings and saved files stay.

use super::fetch_fixtures::url_of;
use crate::browser::cookie::store::{absorb, cookie_sites, forget_site};
use crate::browser::net::mixnet::Network;
use crate::browser::shell::clear_kept::wipe_saves;
use crate::browser::shell::downloads::push;
use crate::browser::shell::kept_now::{cleared_words, kept_line, of, KeptNow, CLEARS, STAYS};
use crate::browser::shell::route::Route;
use crate::browser::shell::types::{DlState, PendingSave, Visit};
use crate::browser::shell::Shell;

const NOW: i64 = 1_791_028_800;

#[test]
fn what_is_kept_is_said_in_words_and_counted() {
    assert_eq!(kept_line(KeptNow::default()), "Nothing kept from browsing");
    let k = KeptNow { visits: 12, sites: 3, downloads: 1 };
    assert_eq!(kept_line(k), "12 visits, cookies of 3 sites, 1 download listed");
    let one = KeptNow { visits: 1, sites: 1, downloads: 2 };
    assert_eq!(kept_line(one), "1 visit, cookies of 1 site, 2 downloads listed");
    assert_eq!(
        cleared_words(k),
        "Cleared 12 visits, cookies of 3 sites and 1 download from the list. Bookmarks, \
         settings and saved files stay."
    );
    assert_eq!(cleared_words(KeptNow::default()), format!("There was nothing to clear. {STAYS}"));
    assert!(!KeptNow::default().any() && k.any());
}

#[test]
fn the_count_is_of_the_window_and_every_cookie_jar() {
    let mut shell = Shell::default();
    let host = String::from("clear-all.example");
    shell.visits.push(Visit {
        url: "https://clear-all.example/".into(),
        title: String::new(),
        host,
        at_ms: 0,
        route: Route::Tor,
    });
    push(&mut shell.downloads, "https://clear-all.example/a.zip", 9, 0, DlState::Saved);
    let raw = "HTTP/1.1 200 OK\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\n\r\n";
    absorb(Network::Tor, &url_of("https://www.clear-all.example/"), raw.as_bytes(), NOW);
    absorb(Network::Nym, &url_of("https://clear-all.example/"), raw.as_bytes(), NOW);
    // The jars are the process's, and other tests fill them meanwhile: the
    // count is held to the sites read the same before it and behind it.
    let sites = || {
        let mut sites = cookie_sites();
        sites.sort();
        sites.dedup();
        sites
    };
    let still = (0..1_000).find_map(|_| {
        let (before, k) = (sites(), of(&shell));
        (before == sites()).then_some((before, k))
    });
    let (sites, k) = still.expect("the jars hold still for one count");
    assert_eq!((k.visits, k.downloads), (1, 1));
    assert_eq!(sites.iter().filter(|s| *s == "clear-all.example").count(), 1);
    assert_eq!(k.sites, sites.len(), "a site with cookies on two networks is one site");
    forget_site("clear-all.example");
    assert!(!cookie_sites().iter().any(|s| s == "clear-all.example"));
}

fn source(rel: &str) -> String {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_browser/src/browser/");
    std::fs::read_to_string(format!("{root}{rel}")).expect(rel)
}

/* What Clear all does, in order, and where the page offers it. */
#[test]
fn clear_all_takes_history_every_cookie_and_the_list() {
    let privacy = source("settings/privacy.rs");
    let at = privacy.find("fn clear_all(").expect("clear_all");
    let body = &privacy[at..at + privacy[at..].find("\n}\n").expect("end")];
    let steps = [
        "let before = kept_now::of(shell);",
        "forget_tabs(tabs);",
        "clear_kept(shell);",
        "let said = cleared_words(before);",
        "state.ui.notice = Some((said, ",
    ];
    let mut last = 0;
    for step in steps {
        let i = body.find(step).unwrap_or_else(|| panic!("{step}"));
        assert!(i >= last, "{step} in its order");
        last = i;
    }
    assert!(!body.contains("bookmark") && !body.contains("store::"), "bookmarks and settings stay");
    let tabs = &privacy[privacy.find("fn forget_tabs(").expect("forget_tabs")..];
    assert!(tabs.contains("keep_current()") && tabs.contains("close_idle("));
    let kept = include_str!("../../../capsule_browser/src/browser/shell/clear_kept.rs");
    let steps = [
        "shell.visits.clear()",
        "load_log::clear()",
        "forget_addresses()",
        "for site in &sites {\n        forget_site(site);\n    }",
        "wipe_saves(&mut shell.saving);\n    shell.saving.clear();\n    shell.downloads.clear();",
    ];
    for step in steps {
        assert!(kept.contains(step), "{step}");
    }
    let saves = kept.contains("store::sync") || kept.contains("store::save");
    assert!(
        !kept.contains("bookmark") && !saves,
        "bookmarks and settings stay, nothing is written"
    );
    let table = source("ui/settings_table.rs");
    assert!(table.contains(
        "const PRIVACY: &[Row] = &[\n    Row::Text(\"Kept now\", Line::KeptNow),\n    Row::Action(\"\", C::ClearAll),\n    Row::Text(\"\", Line::ClearAllNote),"
    ));
    let lines = source("paint/settings/lines.rs");
    assert!(lines.contains("Line::ClearAllNote => (String::from(CLEARS), Ink::Muted),"));
}

/* A save waiting to be written is wiped to zeros, every byte of it,
 * before Clear all lets it go. */
#[test]
fn a_waiting_save_is_wiped_to_zeros() {
    let body = |n: usize| (0..n).map(|i| (i % 251) as u8 | 1).collect::<Vec<u8>>();
    let job = |n| PendingSave {
        url: "https://clear-all.example/a".into(),
        at_ms: 0,
        name: "a".into(),
        body: body(n),
    };
    let mut saving = vec![job(4097), job(1), job(0)];
    wipe_saves(&mut saving);
    let lens: Vec<usize> = saving.iter().map(|j| j.body.len()).collect();
    assert_eq!(lens, [4097, 1, 0], "the same bytes, not a new buffer");
    assert!(saving.iter().all(|j| j.body.iter().all(|&b| b == 0)), "every byte is zero");
}

/* The line under the button says what it takes and what it leaves. */
#[test]
fn the_button_says_what_it_clears_and_what_stays() {
    assert_eq!(
        CLEARS,
        "Clears site data, downloads list and kept records. Bookmarks and settings stay."
    );
}
