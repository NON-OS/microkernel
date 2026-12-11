// NONOS Operating System (AGPL-3.0-or-later)
//! A bare program name is found in PATH as a shell finds it, and a name
//! that is a path, empty or holds a NUL is never searched for.

use crate::search::search;

fn in_store<'a>(files: &'a [&'a str]) -> impl FnMut(&[u8]) -> bool + 'a {
    move |at| files.iter().any(|f| f.as_bytes() == at)
}

#[test]
fn the_first_directory_holding_the_name_wins() {
    let files = ["/a/x", "/b/x", "/b/y.elf"];
    assert_eq!(search(b"x", b"/a:/b", in_store(&files)), Some(b"/a/x".to_vec()));
    assert_eq!(search(b"x", b"/b:/a", in_store(&files)), Some(b"/b/x".to_vec()));
    assert_eq!(
        search(b"y", b"/a:/b/", in_store(&files)),
        Some(b"/b/y".to_vec()),
        "an image by its .elf"
    );
    assert_eq!(search(b"z", b"/a:/b", in_store(&files)), None);
}

#[test]
fn an_empty_entry_is_never_the_working_directory() {
    let mut asked = Vec::new();
    let found = search(b"x", b"::/a:", |at: &[u8]| {
        asked.push(at.to_vec());
        false
    });
    assert_eq!(found, None);
    assert_eq!(asked, [b"/a/x".to_vec(), b"/a/x.elf".to_vec()], "only /a is asked");
}

#[test]
fn a_path_an_empty_name_or_a_nul_is_not_searched() {
    for name in [&b"a/x"[..], b"/x", b"", b"x\0y"] {
        assert_eq!(search(name, b"/a", |_: &[u8]| true), None, "{name:?}");
    }
}
