//! Where an image install takes each chunk from: the cache, then the install
//! medium, then the network, each held to the list. Every chunk kept or on
//! the medium installs with no mirror; a chunk or the list missing is the
//! refusal of an image built without one; bytes that are not the chunk fall
//! through, and the install is refused when no source holds it.

use std::cell::RefCell;

use nonos_app_image::{chunk_list, ChunkList};

use super::image_local::{chunk, needs_mirror, Source, ORDER};

const CHUNK: u32 = 65536;

/// An image of three and a bit chunks, its list and its pin.
fn image() -> (Vec<u8>, Vec<u8>, [u8; 32]) {
    let img: Vec<u8> = (0..(3 * CHUNK as usize + 100)).map(|i| (i * 7 + i / 251) as u8).collect();
    let list = chunk_list(&img, CHUNK).unwrap();
    let pin = *blake3::hash(&list).as_bytes();
    (img, list, pin)
}

fn piece(img: &[u8], list: &ChunkList, i: usize) -> Vec<u8> {
    let r = list.range(i).unwrap();
    img[r.start as usize..r.end as usize].to_vec()
}

fn spoiled(mut b: Vec<u8>) -> Vec<u8> {
    b[10] ^= 1;
    b
}

/// Chunk `i` from sources each giving `given(source)`, and the sources asked.
fn take(
    list: &ChunkList,
    i: usize,
    given: impl Fn(Source) -> Option<Vec<u8>>,
) -> (Option<Vec<u8>>, Vec<Source>) {
    let asked = RefCell::new(Vec::new());
    let got = chunk(list, i, |s| {
        asked.borrow_mut().push(s);
        given(s)
    });
    (got, asked.into_inner())
}

#[test]
fn the_cache_is_asked_first_then_the_medium_then_the_network() {
    assert_eq!(ORDER, [Source::Cache, Source::Medium, Source::Network]);
}

#[test]
fn every_chunk_kept_and_no_mirror_installs_the_image_whole() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    assert!(!needs_mirror(true, list.count(), list.count()));
    let mut out = Vec::new();
    for i in 0..list.count() {
        let (got, asked) = take(&list, i, |s| (s == Source::Cache).then(|| piece(&img, &list, i)));
        assert_eq!(asked, [Source::Cache]);
        out.extend(got.unwrap());
    }
    assert_eq!(out, img);
}

#[test]
fn the_whole_image_on_the_medium_and_no_mirror_installs_with_no_network() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    let mut out = Vec::new();
    for i in 0..list.count() {
        let (got, asked) = take(&list, i, |s| (s == Source::Medium).then(|| piece(&img, &list, i)));
        assert_eq!(asked, [Source::Cache, Source::Medium]);
        out.extend(got.unwrap());
    }
    assert_eq!(out, img);
}

#[test]
fn a_chunk_missing_with_no_mirror_is_the_old_refusal() {
    let (_, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    assert!(needs_mirror(true, list.count() - 1, list.count()));
    assert_eq!(take(&list, 2, |_| None), (None, ORDER.to_vec()));
}

#[test]
fn the_list_not_kept_with_no_mirror_is_the_old_refusal() {
    assert!(needs_mirror(false, 4, 4));
}

#[test]
fn a_kept_chunk_that_changed_falls_through_and_with_nothing_after_is_refused() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    let good = piece(&img, &list, 1);
    let bad = spoiled(good.clone());
    // Spoiled in the cache, whole on the medium: the medium gives it.
    let (got, asked) = take(&list, 1, |s| match s {
        Source::Cache => Some(bad.clone()),
        Source::Medium => Some(good.clone()),
        Source::Network => panic!("the network is not asked"),
    });
    assert_eq!((got, asked), (Some(good.clone()), vec![Source::Cache, Source::Medium]));
    // Spoiled in the cache and on the medium: the network gives it.
    let (got, _) = take(&list, 1, |s| match s {
        Source::Network => Some(good.clone()),
        _ => Some(bad.clone()),
    });
    assert_eq!(got, Some(good.clone()));
    // Spoiled everywhere, or no mirror: refused, never the wrong bytes.
    assert_eq!(take(&list, 1, |_| Some(bad.clone())).0, None);
    assert_eq!(take(&list, 1, |s| (s != Source::Network).then(|| bad.clone())).0, None);
}

#[test]
fn a_chunk_is_never_one_of_another_place_or_length() {
    let (img, raw, pin) = image();
    let list = ChunkList::parse(&raw, &pin).unwrap();
    assert_eq!(take(&list, 0, |_| Some(piece(&img, &list, 1))).0, None);
    let last = list.count() - 1;
    let mut long = piece(&img, &list, last);
    long.push(0);
    assert_eq!(take(&list, last, |_| Some(long.clone())).0, None);
    assert_eq!(take(&list, list.count(), |_| Some(Vec::new())).0, None);
}
