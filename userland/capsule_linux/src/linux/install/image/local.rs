//! Where an install takes the chunks of an image from: those this machine
//! keeps first, then the install medium, then the mirror, only for what is
//! missing. The kept ones are held to the same list and digests as fetched
//! ones (cache.rs, medium.rs), so a machine with every chunk kept or on its
//! medium installs with no mirror, and one with a chunk missing or no longer
//! its digest asks the mirror for it, or is refused as before.
//! Pure: run.rs and fetch_all.rs ask it.

use alloc::vec::Vec;

use nonos_app_image::ChunkList;

/// Why an image whose list neither this machine keeps nor its medium
/// carries did not install.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absent {
    /// The mirror answered that it does not have the list.
    NotOnMirror,
    /// The network did not bring it: no route up, or no answer.
    NotHereYet,
}

/// `reached`: the route to the mirror is up; `gone`: the mirror answered
/// that it lacks the list. Only that answer is the mirror's lack; any other
/// way the list did not come leaves the program not here yet.
pub fn absent(reached: bool, gone: bool) -> Absent {
    match reached && gone {
        true => Absent::NotOnMirror,
        false => Absent::NotHereYet,
    }
}

/// Whether the install needs the mirror: when the list is not kept, or not
/// every one of `count` chunks is.
pub fn needs_mirror(list_kept: bool, kept: usize, count: usize) -> bool {
    !list_kept || kept < count
}

/// Where a chunk comes from, asked in this order: the cache of this
/// machine, the install medium, then the network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Cache,
    Medium,
    Network,
}

pub const ORDER: [Source; 3] = [Source::Cache, Source::Medium, Source::Network];

/// Chunk `i`: the first bytes `get` gives from a source of `ORDER` that are
/// still chunk `i` of `list`. Bytes that are not fall through to the next
/// source, and None when no source holds it ends the install.
pub fn chunk(
    list: &ChunkList,
    i: usize,
    mut get: impl FnMut(Source) -> Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    ORDER.iter().find_map(|s| get(*s).filter(|b| list.holds(i, b)))
}
