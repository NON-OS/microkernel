//! `install nonos-image-<package>`: the list held to the pin of the market, the
//! missing chunks fetched and kept, then each member read out of its
//! chunks, held to its digest and placed. The listed package is placed
//! under the name of the install, as the content of a tool is (tools_install.rs),
//! so the market binds its policy to it; the rest under their own names,
//! as the packages an index install would have placed. Any refusal stops
//! the install; what was fetched stays in the cache for the next one.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_image::{ChunkList, Head, Role};
use nonos_libc::slice::bytes::debug_line;

use super::super::auth::Verified;
use super::super::http::gone;
use super::super::place::all::unpack_member;
use super::super::{timing, Why};
use super::fetch::{self, Mirror};
use super::fetch_all::{fetch_missing, fetched};
use super::local::{Absent, Source};
use super::member::{carries_program, fits};
use super::named::list_path;
use super::route_pick::Route;
use super::route_use::{chosen, reach};
use super::{assemble, cache, evict, local, medium, open, reuse};

pub fn install(pkg: &str, pin: &[u8; 32]) -> Result<(), Why> {
    timing::timed(|| install_all(pkg, pin))
}

fn install_all(pkg: &str, pin: &[u8; 32]) -> Result<(), Why> {
    // Installed before, and every pack still the one placed: nothing to do.
    if let Some(names) = reuse::already(pkg, pin) {
        say(&alloc::format!("already in place: {} packs, nothing fetched", names.len()));
        super::super::record::closure::keep(pkg, &names)?;
        evict::touch(pin, pkg);
        return Ok(());
    }
    // A mirror is asked for only once something is missing: an image whose
    // list and chunks this machine keeps installs with none (local.rs).
    let mirror = chosen().map(|(at, port, route)| Mirror { at, port, host: at, route });
    let raw = match cache::list(pin).or_else(|| medium::list(pin)) {
        Some(raw) => raw,
        None => {
            let m = needed(mirror.as_ref())?;
            let reached = reach(m).is_ok();
            let path = list_path(pin);
            let got = reached.then(|| fetch::list(m, &path)).flatten();
            let raw = got.ok_or_else(|| match local::absent(reached, gone::was(&path)) {
                Absent::NotOnMirror => not_on_mirror(),
                Absent::NotHereYet => not_here_yet(),
            })?;
            cache::keep_list(pin, &raw);
            raw
        }
    };
    let list = ChunkList::parse(&raw, pin)
        .map_err(|_| refused("its chunk list is not the one the market listed"))?;
    say("provenance Verified: the chunk list is the market's pin");
    timing::packages();
    let on_medium = medium::present(pin, &list);
    if on_medium {
        /* The store and the Terminal word its progress as a copy, not a
         * download (nonos_market_proto Stage::Copying). */
        let _ = nonos_libc::mk_app_install_copying();
    }
    let kept = (0..list.count()).filter(|i| on_medium || cache::present(pin, &list, *i)).count();
    match local::needs_mirror(true, kept, list.count()) {
        true => fetch_missing(needed(mirror.as_ref())?, pin, &list)?,
        false => say(&alloc::format!("all {kept} chunks already here: nothing fetched")),
    }
    let held = &list;
    let mut get = |i: usize| {
        local::chunk(held, i, |from| match from {
            Source::Cache => cache::chunk(pin, held, i),
            Source::Medium if on_medium => medium::chunk(pin, held, i),
            Source::Medium => None,
            Source::Network => mirror.as_ref().and_then(|m| fetched(m, pin, held, i)),
        })
    };
    let mut get = assemble::Chunks::new(&mut get);
    let head =
        assemble::head(&list, &mut get).ok_or_else(|| refused("its head could not be read"))?;
    let head = Head::parse(&head).map_err(|_| refused("its head is not an image"))?;
    let want = super::super::market::hold::wanted();
    if want.is_some() {
        super::super::market::hold::bind_anywhere();
    }
    let (mut names, mut bound) = (Vec::new(), false);
    for member in &head.members {
        fits(member, list.chunk)?;
        let stored = assemble::bytes(&list, &member.at, &mut get)
            .ok_or_else(|| refused("a member could not be read"))?;
        let tar = timing::verifying(|| open::tar(member, stored))
            .ok_or_else(|| refused("a member is not its digest"))?;
        // The member placed under the name of the listing: the one carrying the
        // program a market policy names, or with no policy the listed one.
        let chosen = match want {
            Some(w) => !bound && carries_program(&tar, &w),
            None => member.role == Role::Listed,
        };
        bound |= chosen;
        let name = match chosen {
            true => String::from(pkg),
            false => String::from_utf8_lossy(member.name).into_owned(),
        };
        let files = Verified::checked(tar);
        let pieces = head.version == nonos_app_image::VERSION_PIECES;
        timing::placing(|| unpack_member(&files, &name, chosen, pieces))?;
        names.push(name);
    }
    super::super::record::closure::keep(pkg, &names)?;
    reuse::keep(pin, &names);
    evict::touch(pin, pkg);
    evict::prune(pin);
    Ok(())
}

/// The mirror said it does not have this image's chunk list: the listing is
/// ahead of the mirror, which is no fault of this machine.
fn not_on_mirror() -> Why {
    say("the mirror does not have the chunk list the market listed");
    super::super::refuse::tell("image", "", "not on the mirror yet");
    Why::NOT_ON_MIRROR
}

/// Neither this disk nor its install medium holds the image, and the
/// network did not bring it: said as not here yet, not as a broken download.
fn not_here_yet() -> Why {
    say("not on this machine: neither its disk nor its install medium holds this image");
    super::super::refuse::tell("image", "", "neither this disk nor its install medium holds it");
    Why::NOT_HERE_YET
}

/// The mirror, when one is needed; an image built without one is refused
/// as before, once a chunk or its list is really missing.
fn needed<'a, 'm>(mirror: Option<&'a Mirror<'m>>) -> Result<&'a Mirror<'m>, Why> {
    match mirror {
        Some(m) => {
            if m.route == Route::Fast {
                say("fetching off the mixnet: the fast route is on");
            }
            Ok(m)
        }
        None => {
            say("this image was built without a NONOS package mirror");
            Err(Why::NO_MIRROR)
        }
    }
}

pub(super) fn refused(why: &str) -> Why {
    say(why);
    super::super::refuse::tell("image", "", why);
    Why::PACKAGE
}

pub(super) fn say(line: &str) {
    let line = alloc::format!("[LINUX] image: {line}\n");
    let _ = debug_line(line.as_ref());
}
