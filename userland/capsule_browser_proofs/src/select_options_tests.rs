// NONOS Operating System (AGPL-3.0-or-later)
//! Option selectedness under a hostile select (NKA-2026-097): every walk of
//! the options of a select is paid from the budget of the matcher, :invalid works the
//! selected set out once, so 50,000 options are matched in well under a
//! second; and selectedness still follows HTML on ordinary selects.

use std::time::{Duration, Instant};

use crate::browser::css::matching::{matches, select};
use crate::browser::dom::parse;
use crate::browser::dom::Dom;

const OPTIONS: usize = 50_000;
const QUICK: Duration = Duration::from_secs(2);

fn page(body: &str) -> Dom {
    parse(format!("<html><body><form>{body}</form></body></html>").as_bytes())
}

fn ids(dom: &Dom, tag: &str) -> Vec<usize> {
    (0..dom.nodes.len()).filter(|&i| dom.nodes[i].tag == tag).collect()
}

fn hostile(option: &str) -> Dom {
    page(&format!("<select required>{}</select>", option.repeat(OPTIONS)))
}

#[test]
fn option_checked_over_fifty_thousand_options_ends_quickly() {
    let dom = hostile("<option>");
    assert!(ids(&dom, "option").len() >= OPTIONS);
    let t = Instant::now();
    let hits = select(&dom, "option:checked", usize::MAX);
    assert!(t.elapsed() < QUICK, "{:?}", t.elapsed());
    assert!(hits.len() <= 1);
}

#[test]
fn invalid_on_a_select_of_fifty_thousand_disabled_options_ends_quickly() {
    let dom = hostile("<option disabled>");
    let sel = ids(&dom, "select")[0];
    let t = Instant::now();
    let invalid = matches(&dom, sel, "select:invalid");
    assert!(t.elapsed() < QUICK, "{:?}", t.elapsed());
    assert!(invalid, "nothing is selected, so a required select is missing its value");
}

#[test]
fn selectedness_still_follows_html() {
    let checked = |body: &str| -> Vec<usize> {
        let dom = page(body);
        let opts = ids(&dom, "option");
        (0..opts.len()).filter(|&i| matches(&dom, opts[i], "option:checked")).collect()
    };
    assert_eq!(checked("<select><option>a<option>b</select>"), [0]);
    assert_eq!(checked("<select><option disabled>a<option>b</select>"), [1]);
    assert_eq!(checked("<select><option selected>a<option selected>b<option>c</select>"), [1]);
    assert_eq!(checked("<select size=3><option>a<option>b</select>"), Vec::<usize>::new());
    assert_eq!(checked("<select multiple><option selected>a<option>b<option selected>c</select>"), [0, 2]);
    assert_eq!(checked("<select><optgroup><option>a</optgroup><option selected>b</select>"), [1]);
    let invalid = |body: &str| {
        let dom = page(body);
        matches(&dom, ids(&dom, "select")[0], "select:invalid")
    };
    assert!(invalid("<select required><option value=''>pick<option>a</select>"));
    assert!(!invalid("<select required><option value=''>pick<option selected>a</select>"));
    assert!(!invalid("<select><option value=''>pick</select>"));
}
