// NONOS Operating System (AGPL-3.0-or-later)
//! A property list from any text: nothing panics; every value reached from
//! the root ends no deeper than twice the limit, with no key twice in a dict;
//! and numbers and base64 read come back to what was written.

#![no_main]

use apple_stage1_proofs::installer_firmware::plist::{
    bytes, number, Node, Plist, Value, MAX_DEPTH,
};
use libfuzzer_sys::fuzz_target;

fn walk(v: Value, depth: usize, left: &mut usize) {
    assert!(depth <= 2 * MAX_DEPTH + 1);
    let Some(l) = left.checked_sub(1) else { return };
    *left = l;
    match v.node() {
        Node::Dict(d) => {
            for (i, (key, at)) in d.iter().enumerate() {
                assert!(d[..i].iter().all(|(k, _)| k != key));
                assert_eq!(v.get(key).unwrap().place(), *at);
                walk(v.at(*at), depth + 1, left);
            }
        }
        Node::Array(_) => v.items().unwrap().for_each(|v| walk(v, depth + 1, left)),
        Node::Integer(t) => {
            if let Some(n) = number(t) {
                assert_eq!(number(&n.to_string()), Some(n));
                assert_eq!(number(&format!("{n:#x}")), Some(n));
            }
        }
        Node::Data(t) => {
            let digits = t.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').count();
            assert!(bytes(t).is_none_or(|b| b.len() == digits * 3 / 4));
        }
        _ => {}
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else { return };
    if let Ok(list) = Plist::parse(text) {
        walk(list.root(), 0, &mut 100_000);
    }
});
