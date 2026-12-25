// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! A browser just started sends nothing until the person opens an address:
//! no prefetch, no update check, no icon of its own. Its only ways out of
//! the process are two calls; the network is first looked up by a
//! navigation; and a navigation is queued only by what the person does or
//! by a page they already opened.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src")
}

fn source(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).expect(rel)
}

/// Every source of the browser, as its path under `src` and its text.
fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut stack = vec![root()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let rel = path.strip_prefix(root()).expect("under src").display().to_string();
                out.push((rel, fs::read_to_string(&path).expect("read")));
            }
        }
    }
    assert!(out.len() > 100, "the browser's sources are read: {}", out.len());
    out
}

fn naming(what: &str) -> Vec<String> {
    let mut files: Vec<String> =
        sources().into_iter().filter(|(_, t)| t.contains(what)).map(|(f, _)| f).collect();
    files.sort();
    files
}

fn body<'a>(text: &'a str, head: &str) -> &'a str {
    let at = text.find(head).expect(head);
    &text[at..at + text[at..].find("\n}\n").expect("end")]
}

#[test]
fn the_process_reaches_another_only_through_two_calls() {
    assert_eq!(naming("ipc_call("), ["browser/net/ask.rs", "browser/net/mixnet/call.rs"]);
    for (f, t) in sources() {
        for (i, _) in t.match_indices("clients::") {
            assert!(t[i..].starts_with("clients::vfs"), "{f}: a client other than files");
        }
    }
}

#[test]
fn the_network_is_first_looked_up_by_a_navigation() {
    assert_eq!(naming("sockets_port = "), ["browser/fetch/nav/services.rs"]);
    assert_eq!(naming("lookup(b\"net.sockets\")"), ["browser/fetch/nav/services.rs"]);
    assert_eq!(naming("services::services("), ["browser/fetch/nav/load.rs"]);
    assert_eq!(naming("fetch::load("), ["browser/app/nav.rs"]);
    let nav = source("browser/app/nav.rs");
    let start = body(&nav, "pub(super) fn start_pending(");
    let gate = "let Some(target) = state.pending_nav.take() else {\n        return;\n    };";
    let (gated, loads) = (start.find(gate).expect("the gate"), start.find("fetch::load("));
    assert!(gated < loads.expect("the load"), "only a queued navigation loads");
    /* Until then each tick and each start of a queued fetch stops at once. */
    let stop = "if state.sockets_port == 0 {\n        return false;\n    }";
    for f in ["browser/fetch/tick.rs", "browser/fetch/launch/launch.rs"] {
        let text = source(f);
        let head = if f.ends_with("tick.rs") { "pub fn tick(" } else { "fn launch(" };
        let b = body(&text, head);
        assert!(b[b.find('{').unwrap()..].trim_start_matches(['{', '\n', ' ']).starts_with(stop));
    }
}

#[test]
fn a_fresh_tab_holds_nothing_to_send() {
    let new = source("browser/state/new.rs");
    for empty in [
        "pending_nav: None,",
        "pending_post: None,",
        "sockets_port: 0,",
        "view: View::Home,",
        "fetch: None,",
        "image_queue: Vec::new(),",
        "font_queue: Vec::new(),",
        "css_queue: Vec::new(),",
        "script_queue: Vec::new(),",
        "pool: crate::browser::fetch::Pool::new(),",
    ] {
        assert!(new.contains(empty), "{empty}");
    }
    let app = source("browser/app/browser.rs");
    let open = body(&app, "    pub fn new() -> Self {");
    assert!(!open.contains("fetch") && !open.contains("net::") && !open.contains("pending_nav"));
    let main = source("main.rs");
    let start = body(&main, "pub unsafe extern \"C\" fn _start()");
    assert!(start.contains("browser::start_on_system_network();\n    run(browser::Browser::new)"));
    let net = source("browser/net/mixnet/system_default.rs");
    let chosen = body(&net, "pub fn from_system_default() {");
    assert_eq!(chosen.matches("choose(Network::").count(), 3, "it only picks the network");
    assert!(!chosen.contains("lookup") && !chosen.contains("exchange"));
    let codec = source("browser/shell/store/codec.rs");
    let restored = body(&codec, "pub struct Persisted {");
    assert!(!restored.contains("url") && !restored.contains("tabs"), "no tab reopens");
}

#[test]
fn only_the_person_or_a_page_they_opened_queues_a_navigation() {
    assert_eq!(
        naming("pending_nav = Some("),
        [
            "browser/event/form_send.rs",
            "browser/event/navigate.rs",
            "browser/event/script_nav.rs",
            "browser/fetch/exits/offer.rs",
            "browser/fetch/fail.rs",
            "browser/fetch/redirect.rs",
            "browser/tab_unload.rs",
        ]
    );
    /* A tab unloaded to save memory loads again only once it is shown. */
    let unload = source("browser/tab_unload.rs");
    assert!(body(&unload, "pub fn come_back(").contains("if !core::mem::take(&mut s.unloaded) {"));
    for f in ["browser/tab_switch.rs", "browser/tab_close.rs"] {
        assert!(source(f).contains("come_back(self.active_mut());"), "{f}");
    }
    assert_eq!(
        naming("come_back("),
        ["browser/tab_close.rs", "browser/tab_switch.rs", "browser/tab_unload.rs"]
    );
    let mut callers = naming("navigate(");
    callers.retain(|f| f != "browser/event/navigate.rs");
    assert_eq!(
        callers,
        [
            "browser/event/follow_link.rs",
            "browser/event/list_rows.rs",
            "browser/event/nav_history.rs",
            "browser/event/omnibox_commit.rs",
            "browser/event/on_home_click.rs",
        ]
    );
    /* A fetch starts from a navigation, a page's queue or one in flight. */
    assert_eq!(
        naming("open(w, ").into_iter().chain(naming("open(&mut w, ")).collect::<Vec<_>>(),
        [
            "browser/fetch/nav/relaunch_nav.rs",
            "browser/fetch/pool/start.rs",
            "browser/fetch/nav/load.rs",
        ]
    );
}

#[test]
fn nothing_is_fetched_of_the_browsers_own_accord() {
    for (f, t) in sources() {
        let t = t.to_ascii_lowercase();
        for word in ["favicon", "prefetch", "preconnect", "update check", "telemetry"] {
            assert!(!t.contains(word), "{f} names {word}");
        }
    }
}
