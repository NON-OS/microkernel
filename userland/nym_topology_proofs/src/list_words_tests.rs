// NONOS Operating System (AGPL-3.0-or-later)
//! A node list net.nym refused said only "directory sync failed, code 20"
//! on the log, one number for an error page, an unreadable list and a list
//! the store would not take. Each refusal now says which it was, in words,
//! at the place it is refused and before the step gives up.

use std::fs;
use std::path::Path;

use crate::directory_sync::list_words::{
    LAYER_MISSING, NOT_A_LIST, NOT_INSTALLED, NO_LEASE, NO_NODE,
};

const ALL: [&[u8]; 5] = [NOT_A_LIST, NO_NODE, LAYER_MISSING, NOT_INSTALLED, NO_LEASE];

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_nym/src/directory_sync");
    fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn each_refusal_is_plain_words_said_apart() {
    for (i, a) in ALL.iter().enumerate() {
        let text = core::str::from_utf8(a).expect("utf-8");
        assert!(text.chars().all(|c| c.is_ascii_graphic() || c == ' '), "{text}");
        assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}: a number, not words");
        assert!(text.len() < 120, "{text}: one log line");
        for b in &ALL[i + 1..] {
            assert_ne!(a, b, "two refusals read alike");
        }
    }
}

/// `site` says `word` on the line before it returns `code`.
fn says_before(site: &str, word: &str, code: &str) {
    let text = source(site);
    let said = format!("say_text(b\"directory refused:\", super::list_words::{word});");
    let at = text.find(&said).unwrap_or_else(|| panic!("{site}: {word} is not said"));
    let next = text[at..].lines().nth(1).unwrap_or("");
    assert!(next.contains(code), "{site}: {word} is said, then {next:?} and not {code}");
}

#[test]
fn every_list_refused_says_why_where_it_is_refused() {
    says_before("fetch_at.rs", "NOT_A_LIST", "return Err(20)");
    says_before("roles.rs", "NO_NODE", "return Err(20)");
    says_before("stages.rs", "LAYER_MISSING", "Step::Failed(13)");
    says_before("stage_exits.rs", "NOT_INSTALLED", "Step::Failed(20)");
    says_before("https.rs", "NO_LEASE", "return Err(code)");
}

#[test]
fn the_lease_poll_of_the_gateway_dial_stays_quiet() {
    // connect_tick asks lease_held every tick; only a directory fetch
    // that is turned away says so.
    assert!(!source("lease.rs").contains("list_words"));
}
