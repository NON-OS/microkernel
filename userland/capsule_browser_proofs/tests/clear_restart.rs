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

//! A site visited, its cookies set on two networks, a file downloaded from
//! it, its address remembered and its page loads logged, in a window that
//! also keeps a bookmark and a setting of the person's: after Clear all,
//! and after the browser is started again from what it wrote to disk,
//! nothing of the site can be read back. Every kind of thing the Site
//! data page counts is looked for (shell/site_data.rs `Kept`, matched
//! whole, so a kind added there must be looked for here), with the
//! downloads list, a save still waiting to be written, the reader's copy
//! of the page and the record on disk. The test fails naming each piece
//! that remains. Its own binary: Clear all empties what the whole process
//! keeps, which other tests read.

use capsule_browser_proofs::browser::cookie::store::{absorb, cookie_sites};
use capsule_browser_proofs::browser::fetch::load_log;
use capsule_browser_proofs::browser::fetch::pool::{Idle, Pool};
use capsule_browser_proofs::browser::fetch::wire::{Refused, Resolved, Wire};
use capsule_browser_proofs::browser::net::mixnet::{Network, Way};
use capsule_browser_proofs::browser::net::{remember, remembered_hosts, Recv, Source};
use capsule_browser_proofs::browser::omnibox::History;
use capsule_browser_proofs::browser::reader::extract::{Article, Para};
use capsule_browser_proofs::browser::shell::clear_kept::clear_kept;
use capsule_browser_proofs::browser::shell::downloads::push;
use capsule_browser_proofs::browser::shell::route::Route;
use capsule_browser_proofs::browser::shell::site_data::Kept;
use capsule_browser_proofs::browser::shell::store::decode::decode;
use capsule_browser_proofs::browser::shell::store::merge::{merge, Removed};
use capsule_browser_proofs::browser::shell::store::record::fixed;
use capsule_browser_proofs::browser::shell::store::Persisted;
use capsule_browser_proofs::browser::shell::types::{DlState, PendingSave, Visit};
use capsule_browser_proofs::browser::shell::Shell;
use capsule_browser_proofs::browser::url;

/// The site cleared, as its pages name it and as the cookie jars do.
const HOST: &str = "www.cleared-site.example";
const SITE: &str = "cleared-site.example";
/// What the person keeps, which Clear all leaves.
const BOOKMARK: &str = "https://kept-bookmark.example/";
const NOW: i64 = 1_791_028_800;

/// A wire that only counts what it is asked to close.
#[derive(Default)]
struct Closes(Vec<u32>);

impl Source for Closes {
    fn recv(&mut self, _: u32, _: &mut [u8]) -> Recv {
        Recv::Empty
    }
    fn now_ms(&self) -> i64 {
        0
    }
}

impl Wire for Closes {
    fn rtc_now(&self) -> u64 {
        20260601000000
    }
    fn wall_ms(&self) -> i64 {
        0
    }
    fn way(&self, _: &str) -> Way {
        Way::Direct
    }
    fn open(&mut self, _: Way) -> Result<u32, Refused> {
        Err(Refused)
    }
    fn cached(&self, _: &str) -> Option<[u8; 4]> {
        None
    }
    fn resolve(&mut self, _: &str) -> Resolved {
        Resolved::Unknown
    }
    fn connect_nb(&mut self, _: u32, _: [u8; 4], _: u16) -> Result<(), Refused> {
        Err(Refused)
    }
    fn poll(&mut self, _: u32) -> Result<u8, Refused> {
        Err(Refused)
    }
    fn send(&mut self, _: u32, _: &[u8]) -> Result<(), Refused> {
        Err(Refused)
    }
    fn sending(&mut self, _: u32) -> Result<bool, Refused> {
        Ok(false)
    }
    fn close(&mut self, handle: u32) {
        self.0.push(handle);
    }
    fn trace(&mut self, _: &[u8]) {}
}

/// One tab: its way back and forward, and the connections it keeps open.
struct Tab {
    history: History,
    pool: Pool,
}

fn idle(host: &str, handle: u32) -> Idle {
    Idle {
        host: String::from(host),
        port: 443,
        https: true,
        handle,
        tls: None,
        buf: Vec::new(),
        consumed: 0,
        tx_seq: 0,
        used: 1,
        since_ms: 0,
        way: Way::Direct,
    }
}

/// The bytes a save writes over `disk` for `shell`, as store/save.rs does.
fn written(disk: &[u8], shell: &Shell) -> Vec<u8> {
    let removed = Removed { bookmarks: &shell.removed_bookmarks, groups: &shell.removed_groups };
    fixed(&mut merge(decode(disk), shell.persisted(), removed))
}

fn names_site(text: &str) -> bool {
    text.contains(SITE)
}

/// Every piece of the site that can still be read back, by name.
fn remains(shell: &Shell, tabs: &[Tab], disk: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = |what: &str, any: bool| {
        if any {
            found.push(String::from(what));
        }
    };
    for kind in [Kept::Cookie, Kept::Visit, Kept::Page, Kept::Connection, Kept::Address, Kept::Load]
    {
        let any = match kind {
            Kept::Cookie => cookie_sites().iter().any(|s| names_site(s)),
            Kept::Visit => shell.visits.iter().any(|v| names_site(&v.url) || names_site(&v.host)),
            Kept::Page => tabs.iter().any(|t| {
                let h = &t.history;
                h.entries.iter().enumerate().any(|(i, u)| i != h.index && names_site(u))
            }),
            Kept::Connection => {
                tabs.iter().any(|t| t.pool.idle.iter().any(|i| names_site(&i.host)))
            }
            Kept::Address => remembered_hosts().iter().any(|h| names_site(h)),
            Kept::Load => load_log::lines().iter().any(|l| names_site(l)),
        };
        seen(&format!("{kind:?}"), any);
    }
    seen("the downloads list", shell.downloads.iter().any(|d| names_site(&d.url)));
    seen("a save waiting to be written", !shell.saving.is_empty());
    let read = shell.article.as_ref().is_some_and(|a| names_site(&a.site) || names_site(&a.title));
    seen("the reader's copy", read);
    seen("the record on disk", disk.windows(SITE.len()).any(|w| w == SITE.as_bytes()));
    found
}

/// A window that went to the site in one tab and elsewhere in another,
/// kept a bookmark of another site and chose a search template.
fn browsed() -> (Shell, Vec<Tab>) {
    let mut shell = Shell::default();
    shell.visits.push(Visit {
        url: format!("https://{HOST}/account?id=7"),
        title: String::from("Account"),
        host: String::from(HOST),
        at_ms: 1,
        route: Route::Tor,
    });
    push(&mut shell.downloads, &format!("https://{HOST}/statement.pdf"), 4096, 2, DlState::Saved);
    /* A second file downloaded, its save still waiting to be written. */
    let waiting = format!("https://{HOST}/letter.pdf");
    push(&mut shell.downloads, &waiting, 6, 4, DlState::Saving);
    shell.saving.push(PendingSave {
        url: waiting,
        at_ms: 4,
        name: String::from("letter.pdf"),
        body: b"%PDF-1".to_vec(),
    });
    /* The page was read in the reader, then the reader closed. */
    shell.article = Some(Article {
        title: format!("Account at {HOST}"),
        site: String::from(HOST),
        paras: vec![Para::Text(String::from("Balance"))],
        words: 1,
    });
    shell.toggle_bookmark(BOOKMARK, "Kept", 3);
    shell.search = Some(String::from("https://search.example/?q=%s"));
    let raw = "HTTP/1.1 200 OK\r\nSet-Cookie: session=1\r\nSet-Cookie: seen=2\r\n\r\n";
    let page = url::parse(&format!("https://{HOST}/")).unwrap();
    absorb(Network::Tor, &page, raw.as_bytes(), NOW);
    absorb(Network::Nym, &page, raw.as_bytes(), NOW);
    remember(HOST, [10, 0, 2, 9]);
    load_log::keep(&format!("DONE https://{HOST}/account in 120 ms over Tor"));
    let mut history = History::new();
    history.entries = vec![
        format!("https://{HOST}/"),
        format!("https://{HOST}/account?id=7"),
        String::from("https://other.example/"),
    ];
    history.index = 2;
    let mut pool = Pool::new();
    pool.idle.push(idle(HOST, 41));
    let other = Tab { history: History::new(), pool: Pool::new() };
    (shell, vec![Tab { history, pool }, other])
}

#[test]
fn after_clear_all_and_a_restart_nothing_of_the_site_is_read_back() {
    let (mut shell, mut tabs) = browsed();
    /* The person changed a setting while the site was open: a record. */
    let disk = written(&fixed(&mut Persisted::default()), &shell);
    let every = [
        "Cookie",
        "Visit",
        "Page",
        "Connection",
        "Address",
        "Load",
        "the downloads list",
        "a save waiting to be written",
        "the reader's copy",
    ];
    assert_eq!(remains(&shell, &tabs, &disk), every, "each piece is there to clear");
    /* Clear all, as settings/privacy.rs runs it: each tab, then the window. */
    let mut w = Closes::default();
    for tab in tabs.iter_mut() {
        tab.history.keep_current();
        tab.pool.close_idle(&mut w);
    }
    clear_kept(&mut shell);
    assert_eq!(w.0, [41], "the connection to it is closed");
    let left = remains(&shell, &tabs, &disk);
    assert!(left.is_empty(), "after Clear all, still read back: {left:?}");
    /* The browser starts again from what is on disk, and saves again. */
    let mut next = Shell::default();
    next.apply(decode(&disk));
    let fresh: Vec<Tab> = Vec::new();
    let left = remains(&next, &fresh, &disk);
    assert!(left.is_empty(), "after a restart, still read back: {left:?}");
    let again = written(&disk, &next);
    assert!(remains(&next, &fresh, &again).is_empty(), "nor in what it writes next");
    /* What the person kept stays. */
    assert!(next.bookmarks.iter().any(|b| b.url == BOOKMARK), "the bookmark stays");
    assert_eq!(next.search.as_deref(), Some("https://search.example/?q=%s"), "the setting stays");
}

/* Clear all runs the tab steps and then clear_kept, and nothing else of
 * it is left to privacy.rs. */
#[test]
fn clear_all_is_the_steps_this_test_runs() {
    let privacy = include_str!("../../capsule_browser/src/browser/settings/privacy.rs");
    let at = privacy.find("fn clear_all(").expect("clear_all");
    let body = &privacy[at..at + privacy[at..].find("\n}\n").expect("end")];
    assert!(body.contains("forget_tabs(tabs);\n    clear_kept(shell);"));
    let tabs = &privacy[privacy.find("fn forget_tabs(").expect("forget_tabs")..];
    let tabs = &tabs[..tabs.find("\n}\n").expect("end")];
    assert!(tabs.contains("tab.ui.history.keep_current();"));
    assert!(tabs.contains("tab.pool.close_idle(&mut NetWire(tab.sockets_port));"));
}
