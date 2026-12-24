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

//! PCI interrupt routing (ACPI 6.5, 6.2.13): each _PRT entry maps a slot's
//! INTA-INTD to a GSI, directly when its Source is 0, or through a link
//! device's current resources. Read after \_PIC, since the answer often
//! depends on the interrupt model. An entry that is not one, or whose link
//! faults, is refused alone, with why, and the others kept; past
//! `MAX_ENTRIES` the rest are refused as one, since no bridge has more.

use super::eval::{child, Eval};
use super::prt_link::link_gsi;
pub use super::route::{entry, refusal, Route, Source, Why};
use crate::exec::{Fault, FaultKind};
use crate::load::Aml;
use crate::namespace::Id;
use crate::object::Object;
use alloc::vec::Vec;

fn bad() -> Fault {
    Fault::new(FaultKind::Type, 0, 0)
}

/// More entries than a bridge's 32 devices with four pins each have.
pub const MAX_ENTRIES: usize = 512;

/// One entry refused, by its place in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Entry(usize, Why),
    /// The link the entry names faulted reading its current resources.
    Link(usize, Fault),
    /// The entries past `MAX_ENTRIES`, this many.
    TooMany(usize),
}

/// A _PRT read: the routes kept, in table order, and the entries refused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Routes {
    pub routes: Vec<Route>,
    pub refused: Vec<Refused>,
}

fn one(aml: &mut Aml, eval: &mut Eval<'_>, at: usize, e: &Object) -> Result<Route, Refused> {
    let Object::Package(e) = e else { return Err(Refused::Entry(at, Why::NotPackage)) };
    let e = e.borrow().clone();
    let Some((slot, pin, source)) = entry(&e) else {
        return Err(Refused::Entry(at, refusal(&e).unwrap_or(Why::BadSource)));
    };
    Ok(match source {
        Source::Gsi(gsi) => Route { slot, pin, link: None, gsi },
        Source::Link(link, index) => {
            let gsi = link_gsi(aml, eval, link, index).map_err(|f| Refused::Link(at, f))?;
            Route { slot, pin, link: Some(link), gsi }
        }
    })
}

/// The routes under `bridge`'s _PRT; None when it has none, a fault when
/// the _PRT itself faults or is not a package.
pub fn routes(aml: &mut Aml, eval: &mut Eval<'_>, bridge: Id) -> Option<Result<Routes, Fault>> {
    let prt = child(aml, eval, bridge, *b"_PRT", Vec::new())?;
    Some(prt.and_then(|p| {
        let Object::Package(p) = p else { return Err(bad()) };
        let entries: Vec<Object> = p.borrow().clone();
        let mut out = Routes::default();
        for (at, e) in entries.iter().take(MAX_ENTRIES).enumerate() {
            match one(aml, eval, at, e) {
                Ok(r) => out.routes.push(r),
                Err(r) => out.refused.push(r),
            }
        }
        if entries.len() > MAX_ENTRIES {
            out.refused.push(Refused::TooMany(entries.len() - MAX_ENTRIES));
        }
        Ok(out)
    }))
}
