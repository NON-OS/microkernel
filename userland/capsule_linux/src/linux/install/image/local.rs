//! Where an install takes the chunks of an image from: those this machine
//! keeps first, the mirror only for what is missing. The kept ones are held
//! to the same list and digests as fetched ones (cache.rs), so a machine with
//! every chunk kept installs with no mirror, and one with a chunk missing or
//! no longer its digest asks the mirror for it, or is refused as before.
//! Pure: run.rs and fetch_all.rs ask it.

use alloc::vec::Vec;

use nonos_app_image::ChunkList;

/// Whether the install needs the mirror: when the list is not kept, or not
/// every one of `count` chunks is.
pub fn needs_mirror(list_kept: bool, kept: usize, count: usize) -> bool {
    !list_kept || kept < count
}

/// The mirror an install goes on with, or None for the refusal of an image
/// built without one, given only when the mirror is needed.
pub fn mirror_if_needed<M>(needed: bool, mirror: Option<M>) -> Result<Option<M>, ()> {
    match (needed, mirror) {
        (false, m) => Ok(m),
        (true, Some(m)) => Ok(Some(m)),
        (true, None) => Err(()),
    }
}

/// Chunk `i`: the kept bytes when they are still its digest, else what
/// `fetch` brings, held to the same digest; None when neither is there, so a
/// kept chunk that changed and no mirror end the install.
pub fn chunk<F>(
    list: &ChunkList,
    i: usize,
    kept: Option<Vec<u8>>,
    fetch: Option<F>,
) -> Option<Vec<u8>>
where
    F: FnOnce() -> Option<Vec<u8>>,
{
    if let Some(b) = kept.filter(|b| list.holds(i, b)) {
        return Some(b);
    }
    fetch.and_then(|f| f()).filter(|b| list.holds(i, b))
}
