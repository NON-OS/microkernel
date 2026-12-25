// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! What each site keeps, as the Site data page says it (shell/site_data.rs):
//! counted under its site, sorted by name, a site keeping nothing not
//! listed, and each kind it keeps said in plain words.

use crate::browser::shell::site_data::{tally, words, Kept, SiteKeeps};

fn of(site: &str, kept: Kept) -> (String, Kept) {
    (String::from(site), kept)
}

#[test]
fn each_thing_is_counted_under_its_site_and_the_sites_are_by_name() {
    let kept = tally([
        of("shop.example", Kept::Cookie),
        of("about.example", Kept::Visit),
        of("shop.example", Kept::Cookie),
        of("shop.example", Kept::Connection),
        of("", Kept::Page),
        of("shop.example", Kept::Load),
        of("about.example", Kept::Cookie),
    ]);
    let sites: Vec<&str> = kept.iter().map(|k| k.site.as_str()).collect();
    assert_eq!(sites, ["about.example", "shop.example"], "by name, nothing without a site");
    let shop = &kept[1];
    assert_eq!((shop.cookies, shop.connections, shop.loads, shop.visits), (2, 1, 1, 0));
    assert_eq!((kept[0].cookies, kept[0].visits), (1, 1), "a site seen again keeps its own row");
}

#[test]
fn what_a_site_keeps_is_said_in_plain_words() {
    let k = SiteKeeps {
        site: "shop.example".into(),
        cookies: 3,
        visits: 1,
        pages: 2,
        connections: 1,
        addresses: 2,
        loads: 1,
    };
    assert_eq!(
        words(&k),
        "3 cookies, 1 visit in History, 2 pages in Back and Forward, 1 open connection, \
         2 remembered addresses, 1 line in about:loads"
    );
    let one = SiteKeeps { site: "a.example".into(), cookies: 1, ..SiteKeeps::default() };
    assert_eq!(words(&one), "1 cookie");
    let visits = SiteKeeps { site: "b.example".into(), visits: 4, ..SiteKeeps::default() };
    assert_eq!(words(&visits), "4 visits in History", "nothing it does not keep is said");
}

/* What a save writes of the window (shell/store/codec.rs): its bookmarks
 * and settings, and nothing a site keeps; the visits and the sites the
 * Site data page lists are in memory only. */
#[test]
fn a_save_writes_nothing_a_site_keeps() {
    use crate::browser::shell::route::Route;
    use crate::browser::shell::store::codec::encode;
    use crate::browser::shell::types::Visit;
    use crate::browser::shell::Shell;
    let mut shell = Shell::default();
    let url = "https://kept-nowhere.example/account?session=7";
    let host = String::from("kept-nowhere.example");
    shell.visits.push(Visit {
        url: url.into(),
        title: "Account".into(),
        host,
        at_ms: 1,
        route: Route::Direct,
    });
    shell.sites =
        tally([of("kept-nowhere.example", Kept::Cookie), of("kept-nowhere.example", Kept::Visit)]);
    let bytes = encode(&shell.persisted());
    assert!(!has_in(&bytes, "kept-nowhere"), "no site, address or visit is written");
    shell.toggle_bookmark(url, "Account", 1);
    assert!(
        has_in(&encode(&shell.persisted()), "kept-nowhere"),
        "a bookmark, which the person chose, is"
    );
}

fn has_in(bytes: &[u8], needle: &str) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
}
