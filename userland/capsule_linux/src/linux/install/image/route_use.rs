//! Which mirror an image install fetches from and by which route: the
//! mixnet mirror this build names, or the fast route when the build has it
//! and the person turned it on, and whether that route is up yet.

use super::super::http::reach::reachable;
use super::super::mirror::parse;
use super::super::Why;
use super::fetch::Mirror;
use super::route_pick::{asked, route, Route};
use crate::linux::file::{key, store_read};

/// The mirror and route this build and setting give, or None without one.
pub(super) fn chosen() -> Option<(&'static str, u16, Route)> {
    let fast_at = fast_mirror();
    let setting = store_read(&key(b"/etc/nonos-install-fast-route"), 16).ok();
    let r = route(cfg!(feature = "install-fast-route"), asked(setting.as_deref()), fast_at);
    let at = match r {
        Route::Fast => fast_at,
        Route::Mixnet => option_env!("NONOS_PACKAGE_MIRROR"),
    };
    let (name, port, _) = parse(at.filter(|m| !m.is_empty())?);
    Some((name, port, r))
}

/// The mirror of the fast route, an address, named when the build was made.
fn fast_mirror() -> Option<&'static str> {
    match cfg!(feature = "install-fast-route") {
        true => option_env!("NONOS_FAST_MIRROR"),
        false => None,
    }
}

/// The route is up: Tor has a circuit, or the fast route needs none.
pub(super) fn reach(m: &Mirror) -> Result<(), Why> {
    match m.route {
        Route::Mixnet => reachable(m.at),
        Route::Fast => Ok(()),
    }
}
